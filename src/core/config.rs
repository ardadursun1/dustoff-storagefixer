use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::types::DustoffError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomRule {
    pub name: String,
    pub target_dirs: Vec<String>,
    pub project_markers: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DustoffConfig {
    pub default_path: Option<PathBuf>,
    #[serde(default)]
    pub ignore_paths: Vec<PathBuf>,
    pub min_age_days: Option<u64>,
    #[serde(default)]
    pub custom_rules: Vec<CustomRule>,
}

pub fn expand_tilde(path: &Path) -> PathBuf {
    let Some(raw) = path.to_str() else {
        return path.to_path_buf();
    };
    if raw == "~" {
        return dirs::home_dir().unwrap_or_else(|| path.to_path_buf());
    }
    if let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    path.to_path_buf()
}

pub fn load_config_from_file(path: &Path) -> Result<DustoffConfig, DustoffError> {
    let content = fs::read_to_string(path).map_err(|source| DustoffError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let mut config: DustoffConfig =
        toml::from_str(&content).map_err(|err| DustoffError::ConfigParse {
            path: path.to_path_buf(),
            message: err.to_string(),
        })?;

    if let Some(default_path) = config.default_path.take() {
        config.default_path = Some(expand_tilde(&default_path));
    }
    config.ignore_paths = config
        .ignore_paths
        .into_iter()
        .map(|p| expand_tilde(&p))
        .collect();

    Ok(config)
}

pub fn load_config_with_search_dirs(
    explicit_path: Option<&Path>,
    cwd: &Path,
    user_config_dir: Option<&Path>,
) -> Result<DustoffConfig, DustoffError> {
    if let Some(path) = explicit_path {
        let expanded = expand_tilde(path);
        if !expanded.exists() {
            return Err(DustoffError::ConfigNotFound(expanded));
        }
        return load_config_from_file(&expanded);
    }

    let local_candidate = cwd.join(".dustoff.toml");
    if local_candidate.is_file() {
        return load_config_from_file(&local_candidate);
    }

    if let Some(cfg_dir) = user_config_dir {
        let user_direct = cfg_dir.join("dustoff.toml");
        if user_direct.is_file() {
            return load_config_from_file(&user_direct);
        }
        let user_nested = cfg_dir.join("dustoff").join("dustoff.toml");
        if user_nested.is_file() {
            return load_config_from_file(&user_nested);
        }
    }

    Ok(DustoffConfig::default())
}

pub fn load_config(explicit_path: Option<&Path>) -> Result<DustoffConfig, DustoffError> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let user_config_dir = dirs::config_dir();
    load_config_with_search_dirs(explicit_path, &cwd, user_config_dir.as_deref())
}

pub fn default_config_path() -> PathBuf {
    dirs::config_dir()
        .map(|dir| dir.join("dustoff.toml"))
        .unwrap_or_else(|| PathBuf::from(".dustoff.toml"))
}

pub fn save_config(
    config: &DustoffConfig,
    explicit_path: Option<&Path>,
) -> Result<PathBuf, DustoffError> {
    let target = explicit_path
        .map(expand_tilde)
        .unwrap_or_else(default_config_path);

    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|source| DustoffError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
    }

    let serialized =
        toml::to_string_pretty(config).map_err(|err| DustoffError::ConfigSerialize {
            path: target.clone(),
            message: err.to_string(),
        })?;

    let tmp_path = target.with_extension("toml.tmp");
    fs::write(&tmp_path, serialized).map_err(|source| DustoffError::Io {
        path: tmp_path.clone(),
        source,
    })?;

    if let Err(source) = fs::rename(&tmp_path, &target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(DustoffError::Io {
            path: target,
            source,
        });
    }

    Ok(target)
}

pub fn resolve_scan_root(cli_path: Option<&Path>, config: &DustoffConfig) -> PathBuf {
    if let Some(path) = cli_path {
        return path.to_path_buf();
    }
    if let Some(default_path) = &config.default_path {
        return default_path.clone();
    }
    PathBuf::from(".")
}

pub fn resolve_older_than(cli_older_than: Option<u64>, config: &DustoffConfig) -> Option<u64> {
    cli_older_than.or(config.min_age_days)
}
