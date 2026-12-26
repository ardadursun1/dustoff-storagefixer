use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use rayon::prelude::*;

use crate::core::scanner;
use crate::core::types::{ArtifactItem, Ecosystem, ScanErrorEntry};

const SECONDS_PER_DAY: u64 = 86_400;

/// Returns known, reproducible global developer cache directories for the current OS.
/// Never returns broad OS temp or cache root directories (e.g. `%TEMP%`, `~/Library/Caches`).
pub fn default_cache_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    #[cfg(target_os = "windows")]
    {
        if let Some(home) = dirs::home_dir() {
            push_unique(
                &mut paths,
                home.join(".cargo").join("registry").join("cache"),
            );
            push_unique(&mut paths, home.join(".nuget").join("packages"));
            push_unique(&mut paths, home.join(".gradle").join("caches"));
        }
        if let Some(local_data) = dirs::data_local_dir() {
            push_unique(&mut paths, local_data.join("pip").join("cache"));
            push_unique(&mut paths, local_data.join("npm-cache"));
        }
        if let Some(roaming_data) = dirs::data_dir() {
            push_unique(&mut paths, roaming_data.join("npm-cache"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            push_unique(
                &mut paths,
                home.join("Library")
                    .join("Developer")
                    .join("Xcode")
                    .join("DerivedData"),
            );
            push_unique(
                &mut paths,
                home.join("Library").join("Caches").join("Homebrew"),
            );
            push_unique(&mut paths, home.join("Library").join("Caches").join("pip"));
            push_unique(&mut paths, home.join(".npm"));
            push_unique(
                &mut paths,
                home.join(".cargo").join("registry").join("cache"),
            );
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(home) = dirs::home_dir() {
            push_unique(&mut paths, home.join(".cache").join("pip"));
            push_unique(&mut paths, home.join(".npm"));
            push_unique(
                &mut paths,
                home.join(".cargo").join("registry").join("cache"),
            );
            push_unique(&mut paths, home.join(".gradle").join("caches"));
        }
    }

    paths
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
fn push_unique(paths: &mut Vec<PathBuf>, candidate: PathBuf) {
    if !paths.iter().any(|existing| existing == &candidate) {
        paths.push(candidate);
    }
}

pub fn is_known_safe_cache_path(path: &Path) -> bool {
    let canonical_target = fs::canonicalize(path).ok();
    default_cache_paths().into_iter().any(|allowed| {
        if allowed == path {
            return true;
        }
        match (&canonical_target, fs::canonicalize(&allowed).ok()) {
            (Some(target), Some(allowed_canon)) => target == &allowed_canon,
            _ => false,
        }
    })
}

pub fn scan_system_caches<F>(
    older_than_days: Option<u64>,
    ignore_paths: &[PathBuf],
    on_item: F,
) -> (Vec<ArtifactItem>, Vec<ScanErrorEntry>)
where
    F: Fn(&ArtifactItem) + Sync,
{
    let cancel = AtomicBool::new(false);
    scan_system_caches_cancellable(older_than_days, ignore_paths, &cancel, on_item)
}

pub fn scan_system_caches_cancellable<F>(
    older_than_days: Option<u64>,
    ignore_paths: &[PathBuf],
    cancel: &AtomicBool,
    on_item: F,
) -> (Vec<ArtifactItem>, Vec<ScanErrorEntry>)
where
    F: Fn(&ArtifactItem) + Sync,
{
    scan_system_caches_in_cancellable(
        &default_cache_paths(),
        older_than_days,
        ignore_paths,
        cancel,
        on_item,
    )
}

pub fn scan_system_caches_in<F>(
    paths: &[PathBuf],
    older_than_days: Option<u64>,
    ignore_paths: &[PathBuf],
    on_item: F,
) -> (Vec<ArtifactItem>, Vec<ScanErrorEntry>)
where
    F: Fn(&ArtifactItem) + Sync,
{
    let cancel = AtomicBool::new(false);
    scan_system_caches_in_cancellable(paths, older_than_days, ignore_paths, &cancel, on_item)
}

pub fn scan_system_caches_in_cancellable<F>(
    paths: &[PathBuf],
    older_than_days: Option<u64>,
    ignore_paths: &[PathBuf],
    cancel: &AtomicBool,
    on_item: F,
) -> (Vec<ArtifactItem>, Vec<ScanErrorEntry>)
where
    F: Fn(&ArtifactItem) + Sync,
{
    if cancel.load(Ordering::Relaxed) {
        return (Vec::new(), Vec::new());
    }

    let candidates: Vec<PathBuf> = paths
        .iter()
        .filter(|path| !scanner::is_ignored(path, ignore_paths))
        .filter(|path| match fs::symlink_metadata(path) {
            Ok(meta) => {
                meta.file_type().is_dir()
                    && !meta.file_type().is_symlink()
                    && !scanner::is_reparse_point_dir(path)
            }
            Err(_) => false,
        })
        .cloned()
        .collect();

    let cutoff = older_than_days.map(|days| {
        let duration = Duration::from_secs(days.saturating_mul(SECONDS_PER_DAY));
        SystemTime::now()
            .checked_sub(duration)
            .unwrap_or(SystemTime::UNIX_EPOCH)
    });

    let computed: Vec<(ArtifactItem, Vec<ScanErrorEntry>)> = candidates
        .into_par_iter()
        .filter_map(|cache_path| {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let (item, item_errors) =
                scanner::measure_artifact_cancellable(cache_path, Ecosystem::SystemCache, cancel);
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let is_non_empty = item.file_count > 0 || item.size_bytes > 0;
            let passes_filter = cutoff.is_none_or(|cutoff_time| item.last_modified <= cutoff_time);
            if is_non_empty && passes_filter {
                on_item(&item);
            }
            Some((item, item_errors))
        })
        .collect();

    if cancel.load(Ordering::Relaxed) {
        return (Vec::new(), Vec::new());
    }

    let mut items = Vec::new();
    let mut errors = Vec::new();
    for (item, item_errors) in computed {
        errors.extend(item_errors);
        if item.file_count == 0 && item.size_bytes == 0 {
            continue;
        }
        if let Some(cutoff_time) = cutoff {
            if item.last_modified > cutoff_time {
                continue;
            }
        }
        items.push(item);
    }

    (items, errors)
}
