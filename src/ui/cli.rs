use std::path::PathBuf;

use clap::Parser;

use dustoff_storagefixer::core::types::DeleteMode;

#[derive(Parser, Debug)]
#[command(
    name = "dustoff",
    version,
    about = "Scan and safely clean reproducible developer build/cache artifacts"
)]
pub struct Cli {
    /// Root directory to scan (falls back to config default_path, then '.')
    pub path: Option<PathBuf>,

    /// Only include artifacts untouched for at least N days
    #[arg(long, value_name = "DAYS")]
    pub older_than: Option<u64>,

    /// Report reclaimable space without deleting anything
    #[arg(long)]
    pub dry_run: bool,

    /// Bypass OS Trash and delete permanently
    #[arg(long)]
    pub permanent: bool,

    /// Include known global developer caches (Cargo, NuGet, Gradle, pip, npm, Xcode)
    #[arg(long)]
    pub system: bool,

    /// Path to a custom TOML config file
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Print directory/file size breakdown with percentage bars
    #[arg(long)]
    pub analyze: bool,

    /// List largest files above threshold in MiB (default: 100)
    #[arg(long, value_name = "MB", num_args = 0..=1, default_missing_value = "100")]
    pub large_files: Option<u64>,
}

impl Cli {
    pub fn delete_mode(&self) -> DeleteMode {
        if self.dry_run {
            DeleteMode::DryRun
        } else if self.permanent {
            DeleteMode::Permanent
        } else {
            DeleteMode::Trash
        }
    }
}
