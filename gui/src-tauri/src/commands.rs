use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use dustoff_storagefixer::core::analyzer;
use dustoff_storagefixer::core::cleaner;
use dustoff_storagefixer::core::config;
use dustoff_storagefixer::core::large_files::{self, LargeFileOptions, BYTES_PER_MIB};
use dustoff_storagefixer::core::rules;
use dustoff_storagefixer::core::scanner;
use dustoff_storagefixer::core::system_caches;
use dustoff_storagefixer::core::types::{
    ArtifactItem, DeleteMode, DeleteReport, DiskAnalysisReport, Ecosystem, FailedItem,
    LargeFileItem, ScanOptions, ScanReport,
};

#[tauri::command]
pub async fn get_default_path() -> Result<String, String> {
    tokio::task::spawn_blocking(|| {
        let cfg = config::load_config(None).unwrap_or_default();
        if let Some(default_path) = cfg.default_path {
            if default_path.exists() {
                return default_path.to_string_lossy().into_owned();
            }
        }
        if let Some(home) = dirs::home_dir() {
            return home.to_string_lossy().into_owned();
        }
        ".".to_string()
    })
    .await
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn analyze_dir(path: String) -> Result<DiskAnalysisReport, String> {
    tokio::task::spawn_blocking(move || {
        let cfg = config::load_config(None).unwrap_or_default();
        let target = PathBuf::from(path);
        analyzer::analyze_directory(&target, &cfg.ignore_paths).map_err(|err| err.to_string())
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn scan_artifacts(
    path: String,
    include_system: bool,
    min_age_days: Option<u64>,
) -> Result<ScanReport, String> {
    tokio::task::spawn_blocking(move || {
        let cfg = config::load_config(None).unwrap_or_default();
        let target = PathBuf::from(path);
        let options = ScanOptions {
            older_than_days: min_age_days.or(cfg.min_age_days),
            max_depth: None,
            ignore_paths: cfg.ignore_paths,
            custom_rules: cfg.custom_rules,
            include_system_caches: include_system,
        };
        scanner::scan(&target, &options).map_err(|err| err.to_string())
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn scan_large_files(path: String, min_size_mb: u64) -> Result<Vec<LargeFileItem>, String> {
    tokio::task::spawn_blocking(move || {
        let cfg = config::load_config(None).unwrap_or_default();
        let target = PathBuf::from(path);
        let options = LargeFileOptions {
            min_size_bytes: min_size_mb.saturating_mul(BYTES_PER_MIB),
            limit: None,
            ignore_paths: cfg.ignore_paths,
        };
        let report =
            large_files::find_large_files(&target, &options).map_err(|err| err.to_string())?;
        Ok(report.items)
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn delete_paths(paths: Vec<String>, permanent: bool) -> Result<DeleteReport, String> {
    tokio::task::spawn_blocking(move || {
        let cfg = config::load_config(None).unwrap_or_default();
        let mode = if permanent {
            DeleteMode::Permanent
        } else {
            DeleteMode::Trash
        };

        let mut report = DeleteReport {
            mode,
            ..Default::default()
        };

        let mut dir_items = Vec::new();
        let mut file_items = Vec::new();

        for raw_path in paths {
            let path = PathBuf::from(&raw_path);
            let metadata = match fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(err) => {
                    report.failed_items.push(FailedItem {
                        path,
                        reason: err.to_string(),
                    });
                    continue;
                }
            };

            if metadata.file_type().is_symlink() {
                report.failed_items.push(FailedItem {
                    path,
                    reason: "Refusing to delete symlink".to_string(),
                });
                continue;
            }

            if metadata.file_type().is_file() {
                let extension = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.to_ascii_lowercase());
                let last_modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                file_items.push(LargeFileItem {
                    path,
                    size_bytes: metadata.len(),
                    extension,
                    last_modified,
                });
                continue;
            }

            if !metadata.file_type().is_dir() {
                report.failed_items.push(FailedItem {
                    path,
                    reason: "Target is neither a file nor a directory".to_string(),
                });
                continue;
            }

            let ecosystem = if system_caches::is_known_safe_cache_path(&path) {
                Some(Ecosystem::SystemCache)
            } else {
                rules::match_artifact_with_custom(&path, &cfg.custom_rules)
            };

            let Some(ecosystem) = ecosystem else {
                report.failed_items.push(FailedItem {
                    path,
                    reason: "Parent marker validation failed".to_string(),
                });
                continue;
            };

            let (size_bytes, file_count) = match analyzer::analyze_directory(&path, &[]) {
                Ok(info) => (info.total_size_bytes, info.total_file_count),
                Err(_) => (0, 0),
            };
            let project_root = path
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| path.clone());
            let last_modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);

            dir_items.push(ArtifactItem {
                path,
                project_root,
                ecosystem,
                size_bytes,
                file_count,
                last_modified,
            });
        }

        if !dir_items.is_empty() {
            let dir_report = cleaner::clean_artifacts_with_rules(&dir_items, mode, &cfg.custom_rules);
            report.reclaimed_bytes = report
                .reclaimed_bytes
                .saturating_add(dir_report.reclaimed_bytes);
            report.deleted_items.extend(dir_report.deleted_items);
            report.failed_items.extend(dir_report.failed_items);
        }

        if !file_items.is_empty() {
            let file_report = cleaner::clean_large_files(&file_items, mode);
            report.reclaimed_bytes = report
                .reclaimed_bytes
                .saturating_add(file_report.reclaimed_bytes);
            for deleted in file_report.deleted_items {
                let project_root = deleted
                    .path
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| deleted.path.clone());
                report.deleted_items.push(ArtifactItem {
                    path: deleted.path,
                    project_root,
                    ecosystem: Ecosystem::Custom,
                    size_bytes: deleted.size_bytes,
                    file_count: 1,
                    last_modified: deleted.last_modified,
                });
            }
            report.failed_items.extend(file_report.failed_items);
        }

        Ok(report)
    })
    .await
    .map_err(|err| err.to_string())?
}
