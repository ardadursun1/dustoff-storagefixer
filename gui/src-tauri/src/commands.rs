use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde::Serialize;
use tauri::State;

use dustoff_storagefixer::core::analyzer;
use dustoff_storagefixer::core::cleaner;
use dustoff_storagefixer::core::config::{self, DustoffConfig};
use dustoff_storagefixer::core::duplicates::{self, DuplicateOptions};
use dustoff_storagefixer::core::large_files::{self, LargeFileOptions, BYTES_PER_MIB};
use dustoff_storagefixer::core::rules;
use dustoff_storagefixer::core::scanner;
use dustoff_storagefixer::core::system_caches;
use dustoff_storagefixer::core::types::{
    ArtifactItem, DeleteMode, DeleteReport, DiskAnalysisReport, DuplicateScanReport, Ecosystem,
    FailedItem, LargeFileItem, ScanOptions, ScanReport,
};

#[derive(Default)]
pub struct ScanState {
    active_cancel: Mutex<Option<Arc<AtomicBool>>>,
}

impl ScanState {
    pub fn begin_scan(&self) -> Arc<AtomicBool> {
        let mut guard = self
            .active_cancel
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(prev) = guard.take() {
            prev.store(true, Ordering::Relaxed);
        }
        let next = Arc::new(AtomicBool::new(false));
        *guard = Some(Arc::clone(&next));
        next
    }

    pub fn cancel_current(&self) {
        let guard = self
            .active_cancel
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(active) = guard.as_ref() {
            active.store(true, Ordering::Relaxed);
        }
    }
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, ScanState>) {
    state.cancel_current();
}

#[derive(Debug, Clone, Serialize)]
pub struct QuickPath {
    pub label: String,
    pub path: String,
    pub kind: String,
}

fn strip_windows_verbatim(raw: &str) -> &str {
    raw.strip_prefix("\\\\?\\").unwrap_or(raw)
}

fn normalize_for_guard(path: &Path) -> String {
    let raw = strip_windows_verbatim(&path.to_string_lossy()).to_string();
    #[cfg(target_os = "windows")]
    {
        let replaced = raw.replace('/', "\\");
        let trimmed = replaced.trim_end_matches('\\');
        if trimmed.len() == 2 && trimmed.as_bytes().get(1) == Some(&b':') {
            format!("{}\\", trimmed.to_ascii_lowercase())
        } else {
            trimmed.to_ascii_lowercase()
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let trimmed = raw.trim_end_matches('/');
        if trimmed.is_empty() {
            "/".to_string()
        } else {
            trimmed.to_string()
        }
    }
}

fn is_protected_single_path(path: &Path) -> bool {
    let norm = normalize_for_guard(path);

    #[cfg(target_os = "windows")]
    {
        // Drive roots such as C:\, D:\
        if norm.len() == 3 && norm.as_bytes().get(1) == Some(&b':') && norm.ends_with('\\') {
            return true;
        }
        let protected = [
            "c:\\windows",
            "c:\\program files",
            "c:\\program files (x86)",
            "c:\\users",
            "c:\\programdata",
            "c:\\system volume information",
            "c:\\$recycle.bin",
        ];
        protected.iter().any(|entry| norm == *entry)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let protected = [
            "/",
            "/system",
            "/usr",
            "/bin",
            "/sbin",
            "/etc",
            "/var",
            "/lib",
            "/boot",
            "/dev",
            "/proc",
            "/sys",
            "/applications",
            "/library",
            "/users",
            "/home",
        ];
        let lower = norm.to_ascii_lowercase();
        protected.iter().any(|entry| lower == *entry)
    }
}

fn is_protected_system_path(path: &Path) -> bool {
    if is_protected_single_path(path) {
        return true;
    }
    if let Ok(canon) = fs::canonicalize(path) {
        if is_protected_single_path(&canon) {
            return true;
        }
    }
    false
}

#[derive(Debug, Clone, Serialize)]
pub struct ConfigResponse {
    pub config: DustoffConfig,
    pub path: String,
}

#[tauri::command]
pub async fn get_config() -> Result<ConfigResponse, String> {
    tokio::task::spawn_blocking(|| {
        let cfg = config::load_config(None).map_err(|err| err.to_string())?;
        let path = config::default_config_path().to_string_lossy().into_owned();
        Ok(ConfigResponse { config: cfg, path })
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn save_config(mut config: DustoffConfig) -> Result<ConfigResponse, String> {
    tokio::task::spawn_blocking(move || {
        config.default_path = config
            .default_path
            .and_then(|p| {
                let trimmed = p.to_string_lossy().trim().to_string();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(trimmed))
                }
            });
        config.ignore_paths = config
            .ignore_paths
            .into_iter()
            .filter_map(|p| {
                let trimmed = p.to_string_lossy().trim().to_string();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(PathBuf::from(trimmed))
                }
            })
            .collect();

        let saved_path = config::save_config(&config, None).map_err(|err| err.to_string())?;
        Ok(ConfigResponse {
            config,
            path: saved_path.to_string_lossy().into_owned(),
        })
    })
    .await
    .map_err(|err| err.to_string())?
}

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
pub async fn get_quick_paths() -> Result<Vec<QuickPath>, String> {
    tokio::task::spawn_blocking(|| {
        let mut items = Vec::new();

        if let Some(home) = dirs::home_dir() {
            if home.exists() {
                items.push(QuickPath {
                    label: "Ana Dizin".to_string(),
                    path: home.to_string_lossy().into_owned(),
                    kind: "home".to_string(),
                });
            }
        }

        if let Some(downloads) = dirs::download_dir() {
            if downloads.exists() {
                items.push(QuickPath {
                    label: "İndirilenler".to_string(),
                    path: downloads.to_string_lossy().into_owned(),
                    kind: "downloads".to_string(),
                });
            }
        }

        #[cfg(target_os = "windows")]
        {
            for letter in b'A'..=b'Z' {
                let drive = format!("{}:\\", letter as char);
                if Path::new(&drive).exists() {
                    items.push(QuickPath {
                        label: drive.clone(),
                        path: drive,
                        kind: "drive".to_string(),
                    });
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            items.push(QuickPath {
                label: "/".to_string(),
                path: "/".to_string(),
                kind: "drive".to_string(),
            });
        }

        items
    })
    .await
    .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn reveal_in_explorer(path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let target = PathBuf::from(&path);
        if !target.exists() {
            return Err(format!("Yol bulunamadı: {path}"));
        }

        #[cfg(target_os = "windows")]
        {
            let cleaned = strip_windows_verbatim(&path).replace('/', "\\");
            Command::new("explorer")
                .arg(format!("/select,{cleaned}"))
                .spawn()
                .map_err(|err| format!("Dosya gezgini açılamadı: {err}"))?;
            Ok(())
        }

        #[cfg(target_os = "macos")]
        {
            Command::new("open")
                .arg("-R")
                .arg(&target)
                .spawn()
                .map_err(|err| format!("Finder açılamadı: {err}"))?;
            Ok(())
        }

        #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
        {
            let dir_to_open = if target.is_dir() {
                target.as_path()
            } else {
                target.parent().unwrap_or(Path::new("/"))
            };
            Command::new("xdg-open")
                .arg(dir_to_open)
                .spawn()
                .map_err(|err| format!("Dosya yöneticisi açılamadı: {err}"))?;
            Ok(())
        }
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn analyze_dir(
    path: String,
    state: State<'_, ScanState>,
) -> Result<Option<DiskAnalysisReport>, String> {
    let cancel = state.begin_scan();
    let cancel_for_task = Arc::clone(&cancel);
    tokio::task::spawn_blocking(move || {
        let cfg = config::load_config(None).unwrap_or_default();
        let target = PathBuf::from(path);
        let report =
            analyzer::analyze_directory_cancellable(&target, &cfg.ignore_paths, &cancel_for_task)
                .map_err(|err| err.to_string())?;
        if cancel_for_task.load(Ordering::Relaxed) {
            return Ok(None);
        }
        Ok(Some(report))
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn scan_artifacts(
    path: String,
    include_system: bool,
    min_age_days: Option<u64>,
    state: State<'_, ScanState>,
) -> Result<Option<ScanReport>, String> {
    let cancel = state.begin_scan();
    let cancel_for_task = Arc::clone(&cancel);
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
        let report = scanner::scan_cancellable(&target, &options, &cancel_for_task, |_| {})
            .map_err(|err| err.to_string())?;
        if cancel_for_task.load(Ordering::Relaxed) {
            return Ok(None);
        }
        Ok(Some(report))
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn scan_large_files(
    path: String,
    min_size_mb: u64,
    state: State<'_, ScanState>,
) -> Result<Option<Vec<LargeFileItem>>, String> {
    let cancel = state.begin_scan();
    let cancel_for_task = Arc::clone(&cancel);
    tokio::task::spawn_blocking(move || {
        let cfg = config::load_config(None).unwrap_or_default();
        let target = PathBuf::from(path);
        let options = LargeFileOptions {
            min_size_bytes: min_size_mb.saturating_mul(BYTES_PER_MIB),
            limit: None,
            ignore_paths: cfg.ignore_paths,
        };
        let report =
            large_files::find_large_files_cancellable(&target, &options, &cancel_for_task)
                .map_err(|err| err.to_string())?;
        if cancel_for_task.load(Ordering::Relaxed) {
            return Ok(None);
        }
        Ok(Some(report.items))
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn scan_duplicates(
    path: String,
    min_size_mb: u64,
    state: State<'_, ScanState>,
) -> Result<Option<DuplicateScanReport>, String> {
    let cancel = state.begin_scan();
    let cancel_for_task = Arc::clone(&cancel);
    tokio::task::spawn_blocking(move || {
        let cfg = config::load_config(None).unwrap_or_default();
        let target = PathBuf::from(path);
        let options = DuplicateOptions {
            min_size_bytes: min_size_mb.saturating_mul(BYTES_PER_MIB),
            ignore_paths: cfg.ignore_paths,
        };
        let report = duplicates::find_duplicates_cancellable(&target, &options, &cancel_for_task)
            .map_err(|err| err.to_string())?;
        if cancel_for_task.load(Ordering::Relaxed) {
            return Ok(None);
        }
        Ok(Some(report))
    })
    .await
    .map_err(|err| err.to_string())?
}

#[tauri::command]
pub async fn delete_analyzed_paths(
    paths: Vec<String>,
    permanent: bool,
) -> Result<DeleteReport, String> {
    tokio::task::spawn_blocking(move || {
        let mode = if permanent {
            DeleteMode::Permanent
        } else {
            DeleteMode::Trash
        };

        let mut report = DeleteReport {
            mode,
            ..Default::default()
        };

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
                    reason: "Sembolik bağlantı silme güvenlik nedeniyle reddedildi".to_string(),
                });
                continue;
            }

            if is_protected_system_path(&path) {
                report.failed_items.push(FailedItem {
                    path,
                    reason: "Kritik sistem dizini silme güvenlik nedeniyle engellendi".to_string(),
                });
                continue;
            }

            let is_dir = metadata.file_type().is_dir();
            let is_file = metadata.file_type().is_file();
            if !is_dir && !is_file {
                report.failed_items.push(FailedItem {
                    path,
                    reason: "Hedef bir dosya veya klasör değil".to_string(),
                });
                continue;
            }

            let (size_bytes, file_count) = if is_file {
                (metadata.len(), 1)
            } else {
                match analyzer::analyze_directory(&path, &[]) {
                    Ok(info) => (info.total_size_bytes, info.total_file_count),
                    Err(_) => (0, 0),
                }
            };

            let result = match mode {
                DeleteMode::DryRun => Ok(()),
                DeleteMode::Trash => trash::delete(&path).map_err(|err| err.to_string()),
                DeleteMode::Permanent => {
                    if is_file {
                        fs::remove_file(&path).map_err(|err| err.to_string())
                    } else {
                        fs::remove_dir_all(&path).map_err(|err| err.to_string())
                    }
                }
            };

            match result {
                Ok(()) => {
                    let project_root = path
                        .parent()
                        .map(|p| p.to_path_buf())
                        .unwrap_or_else(|| path.clone());
                    let last_modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                    report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(size_bytes);
                    report.deleted_items.push(ArtifactItem {
                        path,
                        project_root,
                        ecosystem: Ecosystem::Custom,
                        size_bytes,
                        file_count,
                        last_modified,
                    });
                }
                Err(reason) => {
                    report.failed_items.push(FailedItem { path, reason });
                }
            }
        }

        Ok(report)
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
            let dir_report =
                cleaner::clean_artifacts_with_rules(&dir_items, mode, &cfg.custom_rules);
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
