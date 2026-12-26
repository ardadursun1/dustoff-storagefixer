use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use jwalk::WalkDir;
use rayon::prelude::*;

use crate::core::rules;
use crate::core::system_caches;
use crate::core::types::{
    ArtifactItem, DustoffError, Ecosystem, ScanErrorEntry, ScanOptions, ScanReport,
};

const SECONDS_PER_DAY: u64 = 86_400;

#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
#[cfg(windows)]
const FILE_ATTRIBUTE_OFFLINE: u32 = 0x1000;
#[cfg(windows)]
const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
#[cfg(windows)]
const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

#[cfg(windows)]
pub(crate) fn is_reparse_point_dir(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    fs::symlink_metadata(path)
        .map(|meta| (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
pub(crate) fn is_reparse_point_dir(_path: &Path) -> bool {
    false
}

/// Returns `true` for Windows cloud placeholder files (e.g. OneDrive Files On-Demand).
/// Callers must rely only on local metadata and never open file contents when this is `true`.
#[cfg(windows)]
pub(crate) fn is_cloud_placeholder_file(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    let attrs = metadata.file_attributes();
    (attrs
        & (FILE_ATTRIBUTE_OFFLINE
            | FILE_ATTRIBUTE_RECALL_ON_OPEN
            | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS))
        != 0
}

#[cfg(not(windows))]
pub(crate) fn is_cloud_placeholder_file(_metadata: &fs::Metadata) -> bool {
    false
}

pub(crate) fn is_ignored(path: &Path, ignore_paths: &[PathBuf]) -> bool {
    if ignore_paths.is_empty() {
        return false;
    }
    let canonical_path = fs::canonicalize(path).ok();
    ignore_paths.iter().any(|ignored| {
        if path.starts_with(ignored) {
            return true;
        }
        match (&canonical_path, fs::canonicalize(ignored).ok()) {
            (Some(canon_p), Some(canon_i)) => canon_p.starts_with(canon_i),
            _ => false,
        }
    })
}

pub fn scan(root: &Path, options: &ScanOptions) -> Result<ScanReport, DustoffError> {
    scan_with_progress(root, options, |_| {})
}

pub fn scan_with_progress<F>(
    root: &Path,
    options: &ScanOptions,
    on_item: F,
) -> Result<ScanReport, DustoffError>
where
    F: Fn(&ArtifactItem) + Sync,
{
    let cancel = AtomicBool::new(false);
    scan_cancellable(root, options, &cancel, on_item)
}

pub fn scan_cancellable<F>(
    root: &Path,
    options: &ScanOptions,
    cancel: &AtomicBool,
    on_item: F,
) -> Result<ScanReport, DustoffError>
where
    F: Fn(&ArtifactItem) + Sync,
{
    if cancel.load(Ordering::Relaxed) {
        return Ok(ScanReport::default());
    }
    if !root.exists() {
        return Err(DustoffError::RootNotFound(root.to_path_buf()));
    }
    if !root.is_dir() {
        return Err(DustoffError::RootNotDirectory(root.to_path_buf()));
    }

    let ignore_paths = options.ignore_paths.clone();
    let custom_rules = options.custom_rules.clone();

    let mut walker = WalkDir::new(root)
        .follow_links(false)
        .skip_hidden(false)
        .process_read_dir(move |_depth, _path, _state, children| {
            for entry in children.iter_mut().flatten() {
                if entry.file_type.is_dir() && !entry.file_type.is_symlink() {
                    let entry_path = entry.path();
                    if entry.file_name == ".git"
                        || is_ignored(&entry_path, &ignore_paths)
                        || is_reparse_point_dir(&entry_path)
                    {
                        entry.read_children_path = None;
                        continue;
                    }

                    let is_matched_artifact =
                        entry.file_name.to_str().is_some_and(|name| {
                            rules::is_candidate_dir_name_with_custom(name, &custom_rules)
                        }) && rules::match_artifact_with_custom(&entry_path, &custom_rules)
                            .is_some();

                    if is_matched_artifact {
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
        if cancel.load(Ordering::Relaxed) {
            return Ok(ScanReport::default());
        }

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
        if is_ignored(&path, &options.ignore_paths) || is_reparse_point_dir(&path) {
            continue;
        }
        if let Some(ecosystem) = rules::match_artifact_with_custom(&path, &options.custom_rules) {
            candidates.push((path, ecosystem));
        }
    }

    if cancel.load(Ordering::Relaxed) {
        return Ok(ScanReport::default());
    }

    let cutoff = options.older_than_days.map(|days| {
        let duration = Duration::from_secs(days.saturating_mul(SECONDS_PER_DAY));
        SystemTime::now()
            .checked_sub(duration)
            .unwrap_or(SystemTime::UNIX_EPOCH)
    });

    let computed: Vec<(ArtifactItem, Vec<ScanErrorEntry>)> = candidates
        .into_par_iter()
        .filter_map(|(artifact_path, ecosystem)| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let (item, item_errors) =
                measure_artifact_cancellable(artifact_path, ecosystem, cancel);
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let passes_filter = cutoff.is_none_or(|cutoff_time| item.last_modified <= cutoff_time);
            if passes_filter {
                on_item(&item);
            }
            Some((item, item_errors))
        })
        .collect();

    if cancel.load(Ordering::Relaxed) {
        return Ok(ScanReport::default());
    }

    let mut items = Vec::new();
    let mut seen_paths = HashSet::new();
    for (item, item_errors) in computed {
        errors.extend(item_errors);
        if let Some(cutoff_time) = cutoff {
            if item.last_modified > cutoff_time {
                continue;
            }
        }
        if seen_paths.insert(item.path.clone()) {
            items.push(item);
        }
    }

    if options.include_system_caches && !cancel.load(Ordering::Relaxed) {
        let (cache_items, cache_errors) = system_caches::scan_system_caches_cancellable(
            options.older_than_days,
            &options.ignore_paths,
            cancel,
            &on_item,
        );
        if cancel.load(Ordering::Relaxed) {
            return Ok(ScanReport::default());
        }
        errors.extend(cache_errors);
        for item in cache_items {
            if seen_paths.insert(item.path.clone()) {
                items.push(item);
            }
        }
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

pub(crate) fn measure_artifact_cancellable(
    artifact_path: PathBuf,
    ecosystem: Ecosystem,
    cancel: &AtomicBool,
) -> (ArtifactItem, Vec<ScanErrorEntry>) {
    let mut size_bytes: u64 = 0;
    let mut file_count: u64 = 0;
    let mut newest_modified: Option<SystemTime> = None;
    let mut errors = Vec::new();

    let walker = WalkDir::new(&artifact_path)
        .follow_links(false)
        .skip_hidden(false)
        .process_read_dir(|_depth, _path, _state, children| {
            for entry in children.iter_mut().flatten() {
                if entry.file_type.is_dir()
                    && !entry.file_type.is_symlink()
                    && is_reparse_point_dir(&entry.path())
                {
                    entry.read_children_path = None;
                }
            }
        });

    for entry_result in walker {
        if cancel.load(Ordering::Relaxed) {
            break;
        }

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
                // Fast-path: never touch contents of cloud placeholder files; use local metadata only.
                let _is_placeholder = is_cloud_placeholder_file(&metadata);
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
