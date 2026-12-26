use std::fs;

use crate::core::config::CustomRule;
use crate::core::rules;
use crate::core::system_caches;
use crate::core::types::{
    ArtifactItem, DeleteMode, DeleteReport, Ecosystem, FailedItem, LargeFileDeleteReport,
    LargeFileItem,
};

pub fn clean_artifacts(items: &[ArtifactItem], mode: DeleteMode) -> DeleteReport {
    clean_artifacts_with_rules(items, mode, &[])
}

pub fn clean_artifacts_with_rules(
    items: &[ArtifactItem],
    mode: DeleteMode,
    custom_rules: &[CustomRule],
) -> DeleteReport {
    let mut report = DeleteReport {
        mode,
        ..Default::default()
    };

    for item in items {
        let metadata = match fs::symlink_metadata(&item.path) {
            Ok(meta) => meta,
            Err(err) => {
                report.failed_items.push(FailedItem {
                    path: item.path.clone(),
                    reason: err.to_string(),
                });
                continue;
            }
        };

        if metadata.file_type().is_symlink() {
            report.failed_items.push(FailedItem {
                path: item.path.clone(),
                reason: "Refusing to delete symlink".to_string(),
            });
            continue;
        }

        if !metadata.file_type().is_dir() {
            report.failed_items.push(FailedItem {
                path: item.path.clone(),
                reason: "Target is not a directory".to_string(),
            });
            continue;
        }

        if item.ecosystem == Ecosystem::SystemCache {
            if !system_caches::is_known_safe_cache_path(&item.path) {
                report.failed_items.push(FailedItem {
                    path: item.path.clone(),
                    reason: "Path is not a recognized safe system cache".to_string(),
                });
                continue;
            }
        } else if rules::match_artifact_with_custom(&item.path, custom_rules).is_none() {
            report.failed_items.push(FailedItem {
                path: item.path.clone(),
                reason: "Parent marker validation failed".to_string(),
            });
            continue;
        }

        match mode {
            DeleteMode::DryRun => {
                report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(item.size_bytes);
                report.deleted_items.push(item.clone());
            }
            DeleteMode::Trash => match trash::delete(&item.path) {
                Ok(()) => {
                    report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(item.size_bytes);
                    report.deleted_items.push(item.clone());
                }
                Err(err) => {
                    report.failed_items.push(FailedItem {
                        path: item.path.clone(),
                        reason: err.to_string(),
                    });
                }
            },
            DeleteMode::Permanent => match fs::remove_dir_all(&item.path) {
                Ok(()) => {
                    report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(item.size_bytes);
                    report.deleted_items.push(item.clone());
                }
                Err(err) => {
                    report.failed_items.push(FailedItem {
                        path: item.path.clone(),
                        reason: err.to_string(),
                    });
                }
            },
        }
    }

    report
}

pub fn clean_large_files(items: &[LargeFileItem], mode: DeleteMode) -> LargeFileDeleteReport {
    let mut report = LargeFileDeleteReport {
        mode,
        ..Default::default()
    };

    for item in items {
        let metadata = match fs::symlink_metadata(&item.path) {
            Ok(meta) => meta,
            Err(err) => {
                report.failed_items.push(FailedItem {
                    path: item.path.clone(),
                    reason: err.to_string(),
                });
                continue;
            }
        };

        if metadata.file_type().is_symlink() {
            report.failed_items.push(FailedItem {
                path: item.path.clone(),
                reason: "Refusing to delete symlink".to_string(),
            });
            continue;
        }

        if !metadata.file_type().is_file() {
            report.failed_items.push(FailedItem {
                path: item.path.clone(),
                reason: "Target is not a regular file".to_string(),
            });
            continue;
        }

        match mode {
            DeleteMode::DryRun => {
                report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(item.size_bytes);
                report.deleted_items.push(item.clone());
            }
            DeleteMode::Trash => match trash::delete(&item.path) {
                Ok(()) => {
                    report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(item.size_bytes);
                    report.deleted_items.push(item.clone());
                }
                Err(err) => {
                    report.failed_items.push(FailedItem {
                        path: item.path.clone(),
                        reason: err.to_string(),
                    });
                }
            },
            DeleteMode::Permanent => match fs::remove_file(&item.path) {
                Ok(()) => {
                    report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(item.size_bytes);
                    report.deleted_items.push(item.clone());
                }
                Err(err) => {
                    report.failed_items.push(FailedItem {
                        path: item.path.clone(),
                        reason: err.to_string(),
                    });
                }
            },
        }
    }

    report
}
