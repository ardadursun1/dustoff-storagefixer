use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use jwalk::WalkDir;
use rayon::prelude::*;

use crate::core::scanner;
use crate::core::types::{DirEntrySummary, DiskAnalysisReport, DustoffError, ScanErrorEntry};

pub fn analyze_directory(
    root: &Path,
    ignore_paths: &[PathBuf],
) -> Result<DiskAnalysisReport, DustoffError> {
    let cancel = AtomicBool::new(false);
    analyze_directory_cancellable(root, ignore_paths, &cancel)
}

pub fn analyze_directory_cancellable(
    root: &Path,
    ignore_paths: &[PathBuf],
    cancel: &AtomicBool,
) -> Result<DiskAnalysisReport, DustoffError> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(empty_report(root));
    }
    if !root.exists() {
        return Err(DustoffError::RootNotFound(root.to_path_buf()));
    }
    if !root.is_dir() {
        return Err(DustoffError::RootNotDirectory(root.to_path_buf()));
    }

    let read_dir = fs::read_dir(root).map_err(|source| DustoffError::Io {
        path: root.to_path_buf(),
        source,
    })?;

    let mut children = Vec::new();
    let mut errors = Vec::new();

    for entry_result in read_dir {
        if cancel.load(Ordering::Relaxed) {
            return Ok(empty_report(root));
        }
        match entry_result {
            Ok(entry) => {
                let path = entry.path();
                if !scanner::is_ignored(&path, ignore_paths) {
                    children.push(path);
                }
            }
            Err(err) => errors.push(ScanErrorEntry {
                path: Some(root.to_path_buf()),
                message: err.to_string(),
            }),
        }
    }

    let measured: Vec<(Option<DirEntrySummary>, Vec<ScanErrorEntry>)> = children
        .into_par_iter()
        .filter_map(|child_path| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            Some(measure_entry(child_path, ignore_paths, cancel))
        })
        .collect();

    if cancel.load(Ordering::Relaxed) {
        return Ok(empty_report(root));
    }

    let mut entries = Vec::new();
    for (maybe_summary, child_errors) in measured {
        errors.extend(child_errors);
        if let Some(summary) = maybe_summary {
            entries.push(summary);
        }
    }

    let total_size_bytes = entries
        .iter()
        .map(|entry| entry.size_bytes)
        .fold(0u64, u64::saturating_add);
    let total_file_count = entries
        .iter()
        .map(|entry| entry.file_count)
        .fold(0u64, u64::saturating_add);

    for entry in &mut entries {
        entry.percentage = if total_size_bytes == 0 {
            0.0
        } else {
            (entry.size_bytes as f64 / total_size_bytes as f64) * 100.0
        };
    }

    entries.sort_by(|a, b| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.name.cmp(&b.name))
    });

    let error_count = errors.len();

    Ok(DiskAnalysisReport {
        root: root.to_path_buf(),
        total_size_bytes,
        total_file_count,
        entries,
        error_count,
        errors,
    })
}

fn empty_report(root: &Path) -> DiskAnalysisReport {
    DiskAnalysisReport {
        root: root.to_path_buf(),
        total_size_bytes: 0,
        total_file_count: 0,
        entries: Vec::new(),
        error_count: 0,
        errors: Vec::new(),
    }
}

fn measure_entry(
    path: PathBuf,
    ignore_paths: &[PathBuf],
    cancel: &AtomicBool,
) -> (Option<DirEntrySummary>, Vec<ScanErrorEntry>) {
    let mut errors = Vec::new();

    if cancel.load(Ordering::Relaxed) {
        return (None, errors);
    }

    let metadata = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(err) => {
            errors.push(ScanErrorEntry {
                path: Some(path),
                message: err.to_string(),
            });
            return (None, errors);
        }
    };

    if metadata.file_type().is_symlink() {
        return (None, errors);
    }

    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());

    if metadata.file_type().is_file() {
        // Fast-path: use local metadata only for cloud placeholder files.
        let _is_placeholder = scanner::is_cloud_placeholder_file(&metadata);
        let last_modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        return (
            Some(DirEntrySummary {
                path,
                name,
                is_dir: false,
                size_bytes: metadata.len(),
                file_count: 1,
                percentage: 0.0,
                last_modified,
            }),
            errors,
        );
    }

    if !metadata.file_type().is_dir() || scanner::is_reparse_point_dir(&path) {
        return (None, errors);
    }

    let ignore_owned = ignore_paths.to_vec();
    let mut size_bytes: u64 = 0;
    let mut file_count: u64 = 0;
    let mut newest_modified: Option<SystemTime> = None;

    let walker = WalkDir::new(&path)
        .follow_links(false)
        .skip_hidden(false)
        .process_read_dir(move |_depth, _path, _state, children| {
            for entry in children.iter_mut().flatten() {
                if entry.file_type.is_dir() && !entry.file_type.is_symlink() {
                    let entry_path = entry.path();
                    if scanner::is_ignored(&entry_path, &ignore_owned)
                        || scanner::is_reparse_point_dir(&entry_path)
                    {
                        entry.read_children_path = None;
                    }
                }
            }
        });

    for entry_result in walker {
        if cancel.load(Ordering::Relaxed) {
            return (None, errors);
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
        if scanner::is_ignored(&entry_path, ignore_paths) {
            continue;
        }

        match fs::symlink_metadata(&entry_path) {
            Ok(file_meta) => {
                // Fast-path: never open cloud placeholder files; read local metadata only.
                let _is_placeholder = scanner::is_cloud_placeholder_file(&file_meta);
                size_bytes = size_bytes.saturating_add(file_meta.len());
                file_count = file_count.saturating_add(1);
                if let Ok(modified) = file_meta.modified() {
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
        .or_else(|| metadata.modified().ok())
        .unwrap_or(SystemTime::UNIX_EPOCH);

    (
        Some(DirEntrySummary {
            path,
            name,
            is_dir: true,
            size_bytes,
            file_count,
            percentage: 0.0,
            last_modified,
        }),
        errors,
    )
}
