use std::fs;

use crate::core::rules;
use crate::core::types::{ArtifactItem, DeleteMode, DeleteReport, FailedItem};

pub fn clean_artifacts(items: &[ArtifactItem], mode: DeleteMode) -> DeleteReport {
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

        if rules::match_artifact(&item.path).is_none() {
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
