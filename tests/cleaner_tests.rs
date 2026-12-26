use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::time::SystemTime;

use tempfile::TempDir;

use dustoff_storagefixer::core::cleaner::clean_artifacts;
use dustoff_storagefixer::core::scanner::scan;
use dustoff_storagefixer::core::types::{ArtifactItem, DeleteMode, Ecosystem, ScanOptions};

fn write_file(path: &Path, content: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    let mut file = File::create(path).expect("create file");
    file.write_all(content).expect("write file");
}

#[test]
fn default_delete_mode_is_trash() {
    assert_eq!(DeleteMode::default(), DeleteMode::Trash);
}

#[test]
fn dry_run_reports_reclaimed_bytes_without_deleting_files() {
    let tmp = TempDir::new().expect("tempdir");
    let proj = tmp.path().join("node-app");
    write_file(&proj.join("package.json"), b"{}");
    let artifact_file = proj.join("node_modules/lib/index.js");
    write_file(&artifact_file, b"console.log('hello');");

    let scan_report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(scan_report.items.len(), 1);

    let delete_report = clean_artifacts(&scan_report.items, DeleteMode::DryRun);
    assert_eq!(delete_report.mode, DeleteMode::DryRun);
    assert_eq!(delete_report.deleted_items.len(), 1);
    assert!(delete_report.failed_items.is_empty());
    assert_eq!(delete_report.reclaimed_bytes, scan_report.total_size_bytes);
    assert!(artifact_file.exists());
}

#[test]
fn permanent_delete_removes_artifact_but_preserves_project_marker() {
    let tmp = TempDir::new().expect("tempdir");
    let proj = tmp.path().join("rust-app");
    let marker = proj.join("Cargo.toml");
    let target = proj.join("target");
    write_file(&marker, b"[package]\nname = \"app\"");
    write_file(&target.join("debug/app.exe"), b"binary");

    let scan_report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(scan_report.items.len(), 1);

    let delete_report = clean_artifacts(&scan_report.items, DeleteMode::Permanent);
    assert_eq!(delete_report.mode, DeleteMode::Permanent);
    assert_eq!(delete_report.deleted_items.len(), 1);
    assert!(delete_report.failed_items.is_empty());
    assert_eq!(delete_report.reclaimed_bytes, scan_report.total_size_bytes);
    assert!(!target.exists());
    assert!(marker.exists());
}

#[test]
fn cleaner_handles_missing_and_unvalidated_items_without_aborting() {
    let tmp = TempDir::new().expect("tempdir");

    // Valid artifact
    let valid_proj = tmp.path().join("valid-rust");
    write_file(&valid_proj.join("Cargo.toml"), b"[package]");
    write_file(&valid_proj.join("target/out.bin"), b"1234");
    let scan_report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    let valid_item = scan_report.items[0].clone();

    // Missing artifact
    let missing_item = ArtifactItem {
        path: tmp.path().join("missing/target"),
        project_root: tmp.path().join("missing"),
        ecosystem: Ecosystem::Rust,
        size_bytes: 100,
        file_count: 1,
        last_modified: SystemTime::UNIX_EPOCH,
    };

    // Existing directory with no valid parent marker
    let unvalidated_dir = tmp.path().join("plain-folder/target");
    write_file(&unvalidated_dir.join("important.txt"), b"do not delete");
    let unvalidated_item = ArtifactItem {
        path: unvalidated_dir.clone(),
        project_root: tmp.path().join("plain-folder"),
        ecosystem: Ecosystem::Rust,
        size_bytes: 13,
        file_count: 1,
        last_modified: SystemTime::UNIX_EPOCH,
    };

    let report = clean_artifacts(
        &[valid_item, missing_item, unvalidated_item],
        DeleteMode::Permanent,
    );

    assert_eq!(report.deleted_items.len(), 1);
    assert_eq!(report.failed_items.len(), 2);
    assert!(!valid_proj.join("target").exists());
    assert!(unvalidated_dir.join("important.txt").exists());
}

#[test]
fn partial_failure_deletes_valid_item_and_reports_missing_item() {
    let tmp = TempDir::new().expect("tempdir");

    let valid_proj = tmp.path().join("valid-node");
    let marker = valid_proj.join("package.json");
    let valid_artifact = valid_proj.join("node_modules");
    write_file(&marker, b"{}");
    write_file(&valid_artifact.join("index.js"), b"module.exports = 42;");

    let scan_report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(scan_report.items.len(), 1);
    let valid_item = scan_report.items[0].clone();
    let valid_size = valid_item.size_bytes;

    let missing_path = tmp.path().join("ghost-node/node_modules");
    let missing_item = ArtifactItem {
        path: missing_path.clone(),
        project_root: tmp.path().join("ghost-node"),
        ecosystem: Ecosystem::Node,
        size_bytes: 512,
        file_count: 2,
        last_modified: SystemTime::UNIX_EPOCH,
    };

    let report = clean_artifacts(&[valid_item, missing_item], DeleteMode::Permanent);
    assert_eq!(report.deleted_items.len(), 1);
    assert_eq!(report.deleted_items[0].path, valid_artifact);
    assert_eq!(report.reclaimed_bytes, valid_size);
    assert_eq!(report.failed_items.len(), 1);
    assert_eq!(report.failed_items[0].path, missing_path);
    assert!(!report.failed_items[0].reason.is_empty());
    assert!(!valid_artifact.exists());
    assert!(marker.exists());
}
