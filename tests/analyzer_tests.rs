use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::SystemTime;

use serde::Serialize;
use tempfile::TempDir;

use dustoff_storagefixer::core::analyzer::{analyze_directory, analyze_directory_cancellable};
use dustoff_storagefixer::core::cleaner::clean_large_files;
use dustoff_storagefixer::core::large_files::{
    find_large_files, find_large_files_cancellable, LargeFileOptions,
};
use dustoff_storagefixer::core::types::{
    ArtifactItem, DeleteMode, DeleteReport, DirEntrySummary, DiskAnalysisReport, Ecosystem,
    LargeFileDeleteReport, LargeFileItem, LargeFilesReport,
};

fn write_bytes(path: &Path, len: usize) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    let mut file = File::create(path).expect("create file");
    file.write_all(&vec![b'x'; len]).expect("write bytes");
}

#[test]
fn analyzes_nested_directories_with_accurate_sizes_and_percentages() {
    let tmp = TempDir::new().expect("tempdir");

    write_bytes(&tmp.path().join("big/sub/a.bin"), 600);
    write_bytes(&tmp.path().join("big/b.bin"), 150);
    write_bytes(&tmp.path().join("small/c.bin"), 200);
    write_bytes(&tmp.path().join("top.txt"), 50);

    let report = analyze_directory(tmp.path(), &[]).expect("analyze succeeds");
    assert_eq!(report.total_size_bytes, 1_000);
    assert_eq!(report.total_file_count, 4);
    assert_eq!(report.error_count, 0);
    assert_eq!(report.entries.len(), 3);

    assert_eq!(report.entries[0].name, "big");
    assert!(report.entries[0].is_dir);
    assert_eq!(report.entries[0].size_bytes, 750);
    assert_eq!(report.entries[0].file_count, 2);
    assert!((report.entries[0].percentage - 75.0).abs() < 0.01);

    assert_eq!(report.entries[1].name, "small");
    assert!(report.entries[1].is_dir);
    assert_eq!(report.entries[1].size_bytes, 200);
    assert!((report.entries[1].percentage - 20.0).abs() < 0.01);

    assert_eq!(report.entries[2].name, "top.txt");
    assert!(!report.entries[2].is_dir);
    assert_eq!(report.entries[2].size_bytes, 50);
    assert!((report.entries[2].percentage - 5.0).abs() < 0.01);
}

#[test]
fn supports_drill_down_into_subdirectory() {
    let tmp = TempDir::new().expect("tempdir");
    write_bytes(&tmp.path().join("parent/child_a/file1.bin"), 300);
    write_bytes(&tmp.path().join("parent/child_b.bin"), 100);

    let top = analyze_directory(tmp.path(), &[]).expect("top analyze");
    assert_eq!(top.entries.len(), 1);
    assert_eq!(top.entries[0].name, "parent");

    let drilled = analyze_directory(&top.entries[0].path, &[]).expect("drill-down analyze");
    assert_eq!(drilled.total_size_bytes, 400);
    assert_eq!(drilled.entries.len(), 2);
    assert_eq!(drilled.entries[0].name, "child_a");
    assert!((drilled.entries[0].percentage - 75.0).abs() < 0.01);
    assert_eq!(drilled.entries[1].name, "child_b.bin");
    assert!((drilled.entries[1].percentage - 25.0).abs() < 0.01);
}

#[test]
fn finds_large_files_above_threshold_with_limit_and_sorting() {
    let tmp = TempDir::new().expect("tempdir");
    write_bytes(&tmp.path().join("tiny.txt"), 100);
    write_bytes(&tmp.path().join("medium.ISO"), 1_000);
    write_bytes(&tmp.path().join("huge.zip"), 5_000);
    write_bytes(&tmp.path().join("nested/big.bin"), 2_000);

    let report = find_large_files(
        tmp.path(),
        &LargeFileOptions {
            min_size_bytes: 1_000,
            limit: Some(2),
            ignore_paths: Vec::new(),
        },
    )
    .expect("large file scan succeeds");

    assert_eq!(report.error_count, 0);
    assert_eq!(report.items.len(), 2);
    assert_eq!(report.total_size_bytes, 7_000);
    assert_eq!(report.items[0].size_bytes, 5_000);
    assert_eq!(report.items[0].extension.as_deref(), Some("zip"));
    assert_eq!(report.items[1].size_bytes, 2_000);
    assert_eq!(report.items[1].extension.as_deref(), Some("bin"));

    // Verify case-normalized extension when limit is not set
    let all = find_large_files(
        tmp.path(),
        &LargeFileOptions {
            min_size_bytes: 1_000,
            limit: None,
            ignore_paths: Vec::new(),
        },
    )
    .expect("large file scan succeeds");
    assert_eq!(all.items.len(), 3);
    assert_eq!(all.items[2].extension.as_deref(), Some("iso"));
}

#[test]
fn cleans_large_files_with_dry_run_and_partial_failure() {
    assert_eq!(DeleteMode::default(), DeleteMode::Trash);

    let tmp = TempDir::new().expect("tempdir");
    let file_path = tmp.path().join("archive.tar");
    write_bytes(&file_path, 2_048);

    let report = find_large_files(
        tmp.path(),
        &LargeFileOptions {
            min_size_bytes: 1_024,
            limit: None,
            ignore_paths: Vec::new(),
        },
    )
    .expect("scan succeeds");
    assert_eq!(report.items.len(), 1);

    // DryRun leaves the file untouched
    let dry = clean_large_files(&report.items, DeleteMode::DryRun);
    assert_eq!(dry.mode, DeleteMode::DryRun);
    assert_eq!(dry.deleted_items.len(), 1);
    assert_eq!(dry.reclaimed_bytes, 2_048);
    assert!(dry.failed_items.is_empty());
    assert!(file_path.exists());

    // Partial failure: one valid file, one missing file
    let missing = LargeFileItem {
        path: tmp.path().join("missing.bin"),
        size_bytes: 500,
        extension: Some("bin".to_string()),
        last_modified: SystemTime::UNIX_EPOCH,
    };
    let perm = clean_large_files(&[report.items[0].clone(), missing], DeleteMode::Permanent);
    assert_eq!(perm.deleted_items.len(), 1);
    assert_eq!(perm.reclaimed_bytes, 2_048);
    assert_eq!(perm.failed_items.len(), 1);
    assert!(!file_path.exists());
}

#[test]
fn core_reports_implement_serde_serialize() {
    fn assert_serialize<T: Serialize>() {}

    assert_serialize::<Ecosystem>();
    assert_serialize::<ArtifactItem>();
    assert_serialize::<DeleteReport>();
    assert_serialize::<DirEntrySummary>();
    assert_serialize::<DiskAnalysisReport>();
    assert_serialize::<LargeFileItem>();
    assert_serialize::<LargeFilesReport>();
    assert_serialize::<LargeFileDeleteReport>();
}

#[test]
fn analyze_and_large_files_stop_immediately_when_cancelled() {
    let tmp = TempDir::new().expect("tempdir");
    write_bytes(&tmp.path().join("dir/big.bin"), 4_096);

    let cancel = AtomicBool::new(true);

    let analysis =
        analyze_directory_cancellable(tmp.path(), &[], &cancel).expect("returns cleanly");
    assert!(analysis.entries.is_empty());
    assert_eq!(analysis.total_size_bytes, 0);

    let large = find_large_files_cancellable(
        tmp.path(),
        &LargeFileOptions {
            min_size_bytes: 1,
            limit: None,
            ignore_paths: Vec::new(),
        },
        &cancel,
    )
    .expect("returns cleanly");
    assert!(large.items.is_empty());
    assert_eq!(large.total_size_bytes, 0);
}
