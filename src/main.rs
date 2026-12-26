mod ui;

use std::path::Path;
use std::process;

use clap::Parser;
use humansize::{format_size, BINARY};

use dustoff_storagefixer::core::analyzer;
use dustoff_storagefixer::core::cleaner;
use dustoff_storagefixer::core::config;
use dustoff_storagefixer::core::large_files::{self, LargeFileOptions, BYTES_PER_MIB};
use dustoff_storagefixer::core::scanner;
use dustoff_storagefixer::core::types::{DeleteMode, ScanOptions};

use crate::ui::cli::Cli;
use crate::ui::tui;

const BAR_WIDTH: usize = 16;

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

    if cli.analyze {
        run_analyze(&scan_root, &options);
        return;
    }

    if let Some(min_mb) = cli.large_files {
        run_large_files(&scan_root, min_mb, &options);
        return;
    }

    if cli.dry_run {
        run_dry_run(&scan_root, &options);
        return;
    }

    if let Err(err) = tui::run(scan_root, options, cli.delete_mode()) {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn render_bar(percentage: f64) -> String {
    let clamped = percentage.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * BAR_WIDTH as f64).round() as usize;
    let empty = BAR_WIDTH.saturating_sub(filled);
    format!("{}{}", "█".repeat(filled), "░".repeat(empty))
}

fn run_analyze(scan_root: &Path, options: &ScanOptions) {
    let report = match analyzer::analyze_directory(scan_root, &options.ignore_paths) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    println!(
        "Disk analysis for {} ({} total, {} file(s)):",
        report.root.display(),
        format_size(report.total_size_bytes, BINARY),
        report.total_file_count
    );

    if report.entries.is_empty() {
        println!("  (empty)");
    } else {
        for entry in &report.entries {
            let kind = if entry.is_dir { "DIR " } else { "FILE" };
            let bar = render_bar(entry.percentage);
            println!(
                "  [{bar}] {:>5.1}%  {:>10}  [{kind}]  {}",
                entry.percentage,
                format_size(entry.size_bytes, BINARY),
                entry.name
            );
        }
    }

    if report.error_count > 0 {
        eprintln!(
            "Skipped {} path(s) due to permission/read errors.",
            report.error_count
        );
    }
}

fn run_large_files(scan_root: &Path, min_mb: u64, options: &ScanOptions) {
    let lf_options = LargeFileOptions {
        min_size_bytes: min_mb.saturating_mul(BYTES_PER_MIB),
        limit: None,
        ignore_paths: options.ignore_paths.clone(),
    };

    let report = match large_files::find_large_files(scan_root, &lf_options) {
        Ok(report) => report,
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    };

    if report.items.is_empty() {
        println!(
            "No files >= {} found in {}.",
            format_size(report.min_size_bytes, BINARY),
            report.root.display()
        );
    } else {
        println!(
            "Found {} large file(s) >= {} ({} total):",
            report.items.len(),
            format_size(report.min_size_bytes, BINARY),
            format_size(report.total_size_bytes, BINARY)
        );
        for item in &report.items {
            let ext = item.extension.as_deref().unwrap_or("-");
            println!(
                "  {:>10}  [{:<8}]  {}",
                format_size(item.size_bytes, BINARY),
                ext,
                item.path.display()
            );
        }
    }

    if report.error_count > 0 {
        eprintln!(
            "Skipped {} path(s) due to permission/read errors.",
            report.error_count
        );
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
