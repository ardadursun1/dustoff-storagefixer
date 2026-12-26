use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use jwalk::WalkDir;
use rayon::prelude::*;

use crate::core::rules;
use crate::core::types::{ArtifactItem, DustoffError, Ecosystem, ScanErrorEntry, ScanOptions, ScanReport};

const SECONDS_PER_DAY: u64 = 86_400;

pub fn scan(root: &Path, options: &ScanOptions) -> Result<ScanReport, DustoffError> {
    if !root.exists() {
        return Err(DustoffError::RootNotFound(root.to_path_buf()));
    }
    if !root.is_dir() {
        return Err(DustoffError::RootNotDirectory(root.to_path_buf()));
    }

    let mut walker = WalkDir::new(root)
        .follow_links(false)
        .skip_hidden(false)
        .process_read_dir(|_depth, _path, _state, children| {
            for entry in children.iter_mut().flatten() {
                if entry.file_type.is_dir() && !entry.file_type.is_symlink() {
                    if entry.file_name == ".git" {
                        entry.read_children_path = None;
                    } else if entry
                        .file_name
                        .to_str()
                        .is_some_and(rules::is_candidate_dir_name)
                        && rules::match_artifact(&entry.path()).is_some()
                    {
                        entry.read_children_path = None;
                    }
                }
            }
        });

    if let Some(max_depth) = options.max_depth {
        walker = walker.max_depth(max_depth);
    }

    let mut candidates: Vec<(PathBuf, Ecosystem)> = Vec::new();
    let mut errors: Vec<ScanErrorEntry> = Vec::new();

    for entry_result in walker {
        let entry = match entry_result {
            Ok(entry) => entry,
            Err(err) => {
                errors.push(ScanErrorEntry {
                    path: err.path().map(Path::to_path_buf),
                    message: err.to_string(),
                });
                continue;
            }
        };

        if entry.depth == 0 {
            continue;
        }

        let file_type = entry.file_type();
        if !file_type.is_dir() || file_type.is_symlink() {
            continue;
        }

        let path = entry.path();
        if let Some(ecosystem) = rules::match_artifact(&path) {
            candidates.push((path, ecosystem));
        }
    }

    let computed: Vec<(ArtifactItem, Vec<ScanErrorEntry>)> = candidates
        .into_par_iter()
        .map(|(artifact_path, ecosystem)| measure_artifact(artifact_path, ecosystem))
        .collect();

    let cutoff = options.older_than_days.map(|days| {
        let duration = Duration::from_secs(days.saturating_mul(SECONDS_PER_DAY));
        SystemTime::now()
            .checked_sub(duration)
            .unwrap_or(SystemTime::UNIX_EPOCH)
    });

    let mut items = Vec::new();
    for (item, item_errors) in computed {
        errors.extend(item_errors);
        if let Some(cutoff_time) = cutoff {
            if item.last_modified > cutoff_time {
                continue;
            }
        }
        items.push(item);
    }

    items.sort_by(|a, b| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.path.cmp(&b.path))
    });

    let total_size_bytes = items.iter().map(|item| item.size_bytes).sum();

    Ok(ScanReport {
        items,
        total_size_bytes,
        errors,
    })
}

fn measure_artifact(
    artifact_path: PathBuf,
    ecosystem: Ecosystem,
) -> (ArtifactItem, Vec<ScanErrorEntry>) {
    let mut size_bytes: u64 = 0;
    let mut file_count: u64 = 0;
    let mut newest_modified: Option<SystemTime> = None;
    let mut errors = Vec::new();

    for entry_result in WalkDir::new(&artifact_path)
        .follow_links(false)
        .skip_hidden(false)
    {
        let entry = match entry_result {
            Ok(entry) => entry,
            Err(err) => {
                errors.push(ScanErrorEntry {
                    path: err.path().map(Path::to_path_buf),
                    message: err.to_string(),
                });
                continue;
            }
        };

        let file_type = entry.file_type();
        if file_type.is_symlink() || !file_type.is_file() {
            continue;
        }

        let entry_path = entry.path();
        match fs::symlink_metadata(&entry_path) {
            Ok(metadata) => {
                size_bytes = size_bytes.saturating_add(metadata.len());
                file_count = file_count.saturating_add(1);
                if let Ok(modified) = metadata.modified() {
                    newest_modified = match newest_modified {
                        Some(current) if current >= modified => Some(current),
                        _ => Some(modified),
                    };
                }
            }
            Err(err) => {
                errors.push(ScanErrorEntry {
                    path: Some(entry_path),
                    message: err.to_string(),
                });
            }
        }
    }

    let last_modified = newest_modified
        .or_else(|| {
            fs::symlink_metadata(&artifact_path)
                .ok()
                .and_then(|meta| meta.modified().ok())
        })
        .unwrap_or(SystemTime::UNIX_EPOCH);

    let project_root = artifact_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| artifact_path.clone());

    let item = ArtifactItem {
        path: artifact_path,
        project_root,
        ecosystem,
        size_bytes,
        file_count,
        last_modified,
    };

    (item, errors)
}
