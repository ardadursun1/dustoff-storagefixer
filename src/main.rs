mod ui;

use std::path::Path;
use std::process;

use clap::Parser;
use humansize::{format_size, BINARY};

use dustoff_storagefixer::core::cleaner;
use dustoff_storagefixer::core::config;
use dustoff_storagefixer::core::scanner;
use dustoff_storagefixer::core::types::{DeleteMode, ScanOptions};

use crate::ui::cli::Cli;
use crate::ui::tui;

fn main() {
    let cli = Cli::parse();

    let cfg = match config::load_config(cli.config.as_deref()) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    let scan_root = config::resolve_scan_root(cli.path.as_deref(), &cfg);
    let older_than_days = config::resolve_older_than(cli.older_than, &cfg);

    let options = ScanOptions {
        older_than_days,
        max_depth: None,
        ignore_paths: cfg.ignore_paths,
        custom_rules: cfg.custom_rules,
        include_system_caches: cli.system,
    };

    if cli.dry_run {
        run_dry_run(&scan_root, &options);
        return;
    }

    if let Err(err) = tui::run(scan_root, options, cli.delete_mode()) {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn run_dry_run(scan_root: &Path, options: &ScanOptions) {
    let report = match scanner::scan(scan_root, options) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    if report.items.is_empty() {
        println!("No matching artifacts found in {}.", scan_root.display());
    } else {
        println!(
            "Found {} artifact(s) ({} total):",
            report.items.len(),
            format_size(report.total_size_bytes, BINARY)
        );
        for item in &report.items {
            println!(
                "  [{:<8}] {:>10}  ({} files)  {}",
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

    let delete_report = cleaner::clean_artifacts_with_rules(
        &report.items,
        DeleteMode::DryRun,
        &options.custom_rules,
    );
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
