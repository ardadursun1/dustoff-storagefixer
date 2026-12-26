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
    /// Root directory to scan
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Only include artifacts untouched for at least N days
    #[arg(long, value_name = "DAYS")]
    pub older_than: Option<u64>,

    /// Report reclaimable space without deleting anything
    #[arg(long)]
    pub dry_run: bool,

    /// Bypass OS Trash and delete permanently
    #[arg(long)]
    pub permanent: bool,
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
