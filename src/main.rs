mod ui;

use std::process;

use clap::Parser;
use humansize::{format_size, BINARY};

use dustoff_storagefixer::core::cleaner;
use dustoff_storagefixer::core::scanner;
use dustoff_storagefixer::core::types::{DeleteMode, ScanOptions};

use crate::ui::cli::Cli;
use crate::ui::tui;

fn main() {
    let cli = Cli::parse();
    let options = ScanOptions {
        older_than_days: cli.older_than,
        max_depth: None,
    };

    if cli.dry_run {
        run_dry_run(&cli, &options);
        return;
    }

    if let Err(err) = tui::run(cli.path.clone(), options, cli.delete_mode()) {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn run_dry_run(cli: &Cli, options: &ScanOptions) {
    let report = match scanner::scan(&cli.path, options) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    if report.items.is_empty() {
        println!("No matching artifacts found in {}.", cli.path.display());
    } else {
        println!(
            "Found {} artifact(s) ({} total):",
            report.items.len(),
            format_size(report.total_size_bytes, BINARY)
        );
        for item in &report.items {
            println!(
                "  [{:<7}] {:>10}  ({} files)  {}",
                item.ecosystem,
                format_size(item.size_bytes, BINARY),
                item.file_count,
                item.path.display()
            );
        }
    }

    if !report.errors.is_empty() {
        eprintln!(
            "Skipped {} path(s) due to scan errors:",
            report.errors.len()
        );
        for err in &report.errors {
            match &err.path {
                Some(path) => eprintln!("  - {}: {}", path.display(), err.message),
                None => eprintln!("  - {}", err.message),
            }
        }
    }

    let delete_report = cleaner::clean_artifacts(&report.items, DeleteMode::DryRun);
    println!(
        "\nDry run complete: {} artifact(s), {} would be reclaimed. No files were deleted.",
        delete_report.deleted_items.len(),
        format_size(delete_report.reclaimed_bytes, BINARY)
    );
    if !delete_report.failed_items.is_empty() {
        eprintln!(
            "Failed validation for {} item(s):",
            delete_report.failed_items.len()
        );
        for failed in &delete_report.failed_items {
            eprintln!("  - {}: {}", failed.path.display(), failed.reason);
        }
    }
}
