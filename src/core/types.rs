use std::fmt;
use std::path::PathBuf;
use std::time::SystemTime;

use thiserror::Error;

use crate::core::config::CustomRule;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ecosystem {
    Node,
    Rust,
    Python,
    Unity,
    Java,
    SystemCache,
    Custom,
}

impl fmt::Display for Ecosystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Node => "Node.js",
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::Unity => "Unity",
            Self::Java => "Java",
            Self::SystemCache => "SysCache",
            Self::Custom => "Custom",
        };
        f.pad(label)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactItem {
    pub path: PathBuf,
    pub project_root: PathBuf,
    pub ecosystem: Ecosystem,
    pub size_bytes: u64,
    pub file_count: u64,
    pub last_modified: SystemTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeleteMode {
    #[default]
    Trash,
    Permanent,
    DryRun,
}

#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    pub older_than_days: Option<u64>,
    pub max_depth: Option<usize>,
    pub ignore_paths: Vec<PathBuf>,
    pub custom_rules: Vec<CustomRule>,
    pub include_system_caches: bool,
}

#[derive(Debug, Clone)]
pub struct ScanErrorEntry {
    pub path: Option<PathBuf>,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct ScanReport {
    pub items: Vec<ArtifactItem>,
    pub total_size_bytes: u64,
    pub errors: Vec<ScanErrorEntry>,
}

#[derive(Debug, Clone)]
pub struct FailedItem {
    pub path: PathBuf,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct DeleteReport {
    pub mode: DeleteMode,
    pub deleted_items: Vec<ArtifactItem>,
    pub failed_items: Vec<FailedItem>,
    pub reclaimed_bytes: u64,
}

#[derive(Debug, Error)]
pub enum DustoffError {
    #[error("Scan root does not exist: {0}")]
    RootNotFound(PathBuf),

    #[error("Scan root is not a directory: {0}")]
    RootNotDirectory(PathBuf),

    #[error("Config file not found: {0}")]
    ConfigNotFound(PathBuf),

    #[error("Failed to parse config file {path}: {message}")]
    ConfigParse { path: PathBuf, message: String },

    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
