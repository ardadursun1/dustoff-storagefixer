use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use jwalk::WalkDir;
use rayon::prelude::*;

use crate::core::scanner;
use crate::core::types::{DustoffError, LargeFileItem, LargeFilesReport, ScanErrorEntry};

pub const DEFAULT_MIN_SIZE_MIB: u64 = 100;
pub const BYTES_PER_MIB: u64 = 1_048_576;
pub const DEFAULT_MIN_SIZE_BYTES: u64 = DEFAULT_MIN_SIZE_MIB * BYTES_PER_MIB;

#[derive(Debug, Clone)]
pub struct LargeFileOptions {
    pub min_size_bytes: u64,
    pub limit: Option<usize>,
    pub ignore_paths: Vec<PathBuf>,
}

impl Default for LargeFileOptions {
    fn default() -> Self {
        Self {
            min_size_bytes: DEFAULT_MIN_SIZE_BYTES,
            limit: None,
            ignore_paths: Vec::new(),
        }
    }
}

pub fn find_large_files(
    root: &Path,
    options: &LargeFileOptions,
) -> Result<LargeFilesReport, DustoffError> {
    let cancel = AtomicBool::new(false);
    find_large_files_cancellable(root, options, &cancel)
}

pub fn find_large_files_cancellable(
    root: &Path,
    options: &LargeFileOptions,
    cancel: &AtomicBool,
) -> Result<LargeFilesReport, DustoffError> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(empty_report(root, options.min_size_bytes));
    }
    if !root.exists() {
        return Err(DustoffError::RootNotFound(root.to_path_buf()));
    }
    if !root.is_dir() {
        return Err(DustoffError::RootNotDirectory(root.to_path_buf()));
    }

    let ignore_owned = options.ignore_paths.clone();
    let mut candidate_files = Vec::new();
    let mut errors = Vec::new();

    let walker = WalkDir::new(root)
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
            return Ok(empty_report(root, options.min_size_bytes));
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

        let path = entry.path();
        if scanner::is_ignored(&path, &options.ignore_paths) {
            continue;
        }

        candidate_files.push(path);
    }

    if cancel.load(Ordering::Relaxed) {
        return Ok(empty_report(root, options.min_size_bytes));
    }

    let min_size = options.min_size_bytes;
    let inspected: Vec<(Option<LargeFileItem>, Option<ScanErrorEntry>)> = candidate_files
        .into_par_iter()
        .filter_map(|path| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            Some(match fs::symlink_metadata(&path) {
                Ok(meta) => {
                    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                        return Some((None, None));
                    }
                    // Fast-path: never touch contents of cloud placeholder files; use local metadata only.
                    let _is_placeholder = scanner::is_cloud_placeholder_file(&meta);
                    let size_bytes = meta.len();
                    if size_bytes < min_size {
                        return Some((None, None));
                    }
                    let extension = path
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| ext.to_ascii_lowercase());
                    let last_modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                    (
                        Some(LargeFileItem {
                            path,
                            size_bytes,
                            extension,
                            last_modified,
                        }),
                        None,
                    )
                }
                Err(err) => (
                    None,
                    Some(ScanErrorEntry {
                        path: Some(path),
                        message: err.to_string(),
                    }),
                ),
            })
        })
        .collect();

    if cancel.load(Ordering::Relaxed) {
        return Ok(empty_report(root, options.min_size_bytes));
    }

    let mut items = Vec::new();
    for (maybe_item, maybe_err) in inspected {
        if let Some(err) = maybe_err {
            errors.push(err);
        }
        if let Some(item) = maybe_item {
            items.push(item);
        }
    }

    items.sort_by(|a, b| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.path.cmp(&b.path))
    });

    if let Some(limit) = options.limit {
        items.truncate(limit);
    }

    let total_size_bytes = items
        .iter()
        .map(|item| item.size_bytes)
        .fold(0u64, u64::saturating_add);
    let error_count = errors.len();

    Ok(LargeFilesReport {
        root: root.to_path_buf(),
        min_size_bytes: options.min_size_bytes,
        total_size_bytes,
        items,
        error_count,
        errors,
    })
}

fn empty_report(root: &Path, min_size_bytes: u64) -> LargeFilesReport {
    LargeFilesReport {
        root: root.to_path_buf(),
        min_size_bytes,
        total_size_bytes: 0,
        items: Vec::new(),
        error_count: 0,
        errors: Vec::new(),
    }
}
