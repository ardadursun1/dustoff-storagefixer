use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use jwalk::WalkDir;
use rayon::prelude::*;

use crate::core::scanner;
use crate::core::types::{
    DuplicateFile, DuplicateGroup, DuplicateScanReport, DustoffError, ScanErrorEntry,
};

pub const DEFAULT_MIN_SIZE_MIB: u64 = 1;
pub const DEFAULT_MIN_SIZE_BYTES: u64 = DEFAULT_MIN_SIZE_MIB * 1_048_576;
const PARTIAL_HASH_BYTES: usize = 4_096;
const HASH_READ_BUFFER_SIZE: usize = 65_536;

#[derive(Debug, Clone)]
pub struct DuplicateOptions {
    pub min_size_bytes: u64,
    pub ignore_paths: Vec<PathBuf>,
}

impl Default for DuplicateOptions {
    fn default() -> Self {
        Self {
            min_size_bytes: DEFAULT_MIN_SIZE_BYTES,
            ignore_paths: Vec::new(),
        }
    }
}

#[derive(Clone)]
struct FileCandidate {
    path: PathBuf,
    size_bytes: u64,
    last_modified: SystemTime,
}

pub fn find_duplicates(
    root: &Path,
    options: &DuplicateOptions,
) -> Result<DuplicateScanReport, DustoffError> {
    let cancel = AtomicBool::new(false);
    find_duplicates_cancellable(root, options, &cancel)
}

pub fn find_duplicates_cancellable(
    root: &Path,
    options: &DuplicateOptions,
    cancel: &AtomicBool,
) -> Result<DuplicateScanReport, DustoffError> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(empty_report(root, options.min_size_bytes));
    }
    if !root.exists() {
        return Err(DustoffError::RootNotFound(root.to_path_buf()));
    }
    if !root.is_dir() {
        return Err(DustoffError::RootNotDirectory(root.to_path_buf()));
    }

    // Stage 1: Traverse filesystem and group candidates by exact size.
    let mut size_groups: HashMap<u64, Vec<FileCandidate>> = HashMap::new();
    let mut errors = Vec::new();
    let ignore_owned = options.ignore_paths.clone();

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

        let metadata = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(err) => {
                errors.push(ScanErrorEntry {
                    path: Some(path),
                    message: err.to_string(),
                });
                continue;
            }
        };

        if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
            continue;
        }

        // Never open or hash cloud placeholder files (prevents OneDrive auto-download).
        if scanner::is_cloud_placeholder_file(&metadata) {
            continue;
        }

        let size_bytes = metadata.len();
        if size_bytes == 0 || size_bytes < options.min_size_bytes {
            continue;
        }

        let last_modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        size_groups
            .entry(size_bytes)
            .or_default()
            .push(FileCandidate {
                path,
                size_bytes,
                last_modified,
            });
    }

    let size_candidates: Vec<FileCandidate> = size_groups
        .into_values()
        .filter(|group| group.len() >= 2)
        .flatten()
        .collect();

    if size_candidates.is_empty() || cancel.load(Ordering::Relaxed) {
        return Ok(empty_report_with_errors(
            root,
            options.min_size_bytes,
            errors,
        ));
    }

    // Stage 2: Parallel partial (first 4 KB) BLAKE3 hash to eliminate non-matches quickly.
    let partial_results: Vec<Result<([u8; 32], FileCandidate), ScanErrorEntry>> = size_candidates
        .into_par_iter()
        .filter_map(|candidate| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            match compute_partial_hash(&candidate.path) {
                Ok(hash) => Some(Ok((hash, candidate))),
                Err(err) => Some(Err(ScanErrorEntry {
                    path: Some(candidate.path),
                    message: err.to_string(),
                })),
            }
        })
        .collect();

    if cancel.load(Ordering::Relaxed) {
        return Ok(empty_report(root, options.min_size_bytes));
    }

    let mut partial_groups: HashMap<(u64, [u8; 32]), Vec<FileCandidate>> = HashMap::new();
    for result in partial_results {
        match result {
            Ok((hash, candidate)) => {
                partial_groups
                    .entry((candidate.size_bytes, hash))
                    .or_default()
                    .push(candidate);
            }
            Err(err) => errors.push(err),
        }
    }

    let full_candidates: Vec<FileCandidate> = partial_groups
        .into_values()
        .filter(|group| group.len() >= 2)
        .flatten()
        .collect();

    if full_candidates.is_empty() || cancel.load(Ordering::Relaxed) {
        return Ok(empty_report_with_errors(
            root,
            options.min_size_bytes,
            errors,
        ));
    }

    // Stage 3: Parallel full streaming BLAKE3 hash for confirmed duplicates.
    let full_results: Vec<Result<Option<(String, FileCandidate)>, ScanErrorEntry>> =
        full_candidates
            .into_par_iter()
            .filter_map(|candidate| {
                if cancel.load(Ordering::Relaxed) {
                    return None;
                }
                match compute_full_hash(&candidate.path, cancel) {
                    Ok(Some(hash_hex)) => Some(Ok(Some((hash_hex, candidate)))),
                    Ok(None) => Some(Ok(None)),
                    Err(err) => Some(Err(ScanErrorEntry {
                        path: Some(candidate.path),
                        message: err.to_string(),
                    })),
                }
            })
            .collect();

    if cancel.load(Ordering::Relaxed) {
        return Ok(empty_report(root, options.min_size_bytes));
    }

    let mut confirmed_groups: HashMap<(u64, String), Vec<FileCandidate>> = HashMap::new();
    for result in full_results {
        match result {
            Ok(Some((hash_hex, candidate))) => {
                confirmed_groups
                    .entry((candidate.size_bytes, hash_hex))
                    .or_default()
                    .push(candidate);
            }
            Ok(None) => {}
            Err(err) => errors.push(err),
        }
    }

    let mut groups = Vec::new();
    let mut total_wasted_bytes: u64 = 0;
    let mut total_duplicate_files: usize = 0;

    for ((file_size, hash), mut candidates) in confirmed_groups {
        if candidates.len() < 2 {
            continue;
        }
        // Sort oldest/original first so auto-select keeps index 0 safely.
        candidates.sort_by(|a, b| {
            a.last_modified
                .cmp(&b.last_modified)
                .then_with(|| a.path.cmp(&b.path))
        });

        let extra_copies = candidates.len().saturating_sub(1);
        let wasted_bytes = file_size.saturating_mul(extra_copies as u64);
        total_wasted_bytes = total_wasted_bytes.saturating_add(wasted_bytes);
        total_duplicate_files = total_duplicate_files.saturating_add(extra_copies);

        let files = candidates
            .into_iter()
            .map(|c| DuplicateFile {
                path: c.path,
                last_modified: c.last_modified,
            })
            .collect();

        groups.push(DuplicateGroup {
            hash,
            file_size,
            wasted_bytes,
            files,
        });
    }

    groups.sort_by(|a, b| {
        b.wasted_bytes
            .cmp(&a.wasted_bytes)
            .then_with(|| b.file_size.cmp(&a.file_size))
            .then_with(|| a.hash.cmp(&b.hash))
    });

    let error_count = errors.len();

    Ok(DuplicateScanReport {
        root: root.to_path_buf(),
        min_size_bytes: options.min_size_bytes,
        groups,
        total_wasted_bytes,
        total_duplicate_files,
        error_count,
        errors,
    })
}

fn compute_partial_hash(path: &Path) -> std::io::Result<[u8; 32]> {
    let file = File::open(path)?;
    let mut limited = file.take(PARTIAL_HASH_BYTES as u64);
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0u8; PARTIAL_HASH_BYTES];
    loop {
        let bytes_read = limited.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }
    Ok(*hasher.finalize().as_bytes())
}

fn compute_full_hash(path: &Path, cancel: &AtomicBool) -> std::io::Result<Option<String>> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; HASH_READ_BUFFER_SIZE];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }
    Ok(Some(hasher.finalize().to_hex().to_string()))
}

fn empty_report(root: &Path, min_size_bytes: u64) -> DuplicateScanReport {
    empty_report_with_errors(root, min_size_bytes, Vec::new())
}

fn empty_report_with_errors(
    root: &Path,
    min_size_bytes: u64,
    errors: Vec<ScanErrorEntry>,
) -> DuplicateScanReport {
    let error_count = errors.len();
    DuplicateScanReport {
        root: root.to_path_buf(),
        min_size_bytes,
        groups: Vec::new(),
        total_wasted_bytes: 0,
        total_duplicate_files: 0,
        error_count,
        errors,
    }
}
