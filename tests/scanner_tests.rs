use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime};

use tempfile::TempDir;

use dustoff_storagefixer::core::scanner::{scan, scan_cancellable};
use dustoff_storagefixer::core::system_caches::scan_system_caches_in;
use dustoff_storagefixer::core::types::{DustoffError, Ecosystem, ScanOptions};

fn write_file(path: &Path, content: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    let mut file = File::create(path).expect("create file");
    file.write_all(content).expect("write file");
}

#[test]
fn detects_node_artifacts_only_with_package_json() {
    let tmp = TempDir::new().expect("tempdir");

    // Valid Node project
    let valid = tmp.path().join("web-app");
    write_file(&valid.join("package.json"), b"{}");
    write_file(
        &valid.join("node_modules/pkg/index.js"),
        b"module.exports = {};",
    );
    write_file(&valid.join(".next/cache/chunk.js"), b"chunk");

    // Invalid directory without package.json
    let invalid = tmp.path().join("not-node");
    write_file(&invalid.join("node_modules/pkg/index.js"), b"ignore me");
    write_file(&invalid.join(".next/cache/chunk.js"), b"ignore me");

    let report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(report.items.len(), 2);
    assert!(report.items.iter().all(|i| i.ecosystem == Ecosystem::Node));
    assert!(report
        .items
        .iter()
        .any(|i| i.path == valid.join("node_modules")));
    assert!(report.items.iter().any(|i| i.path == valid.join(".next")));
}

#[test]
fn detects_rust_target_only_with_cargo_toml() {
    let tmp = TempDir::new().expect("tempdir");

    let valid = tmp.path().join("my-crate");
    write_file(&valid.join("Cargo.toml"), b"[package]\nname = \"demo\"");
    write_file(&valid.join("target/debug/app"), b"binarydata");

    let invalid = tmp.path().join("random");
    write_file(&invalid.join("target/notes.txt"), b"keep me");

    let report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].ecosystem, Ecosystem::Rust);
    assert_eq!(report.items[0].path, valid.join("target"));
}

#[test]
fn detects_python_artifacts_with_supported_markers() {
    let tmp = TempDir::new().expect("tempdir");

    let with_pyproject = tmp.path().join("py-pyproject");
    write_file(&with_pyproject.join("pyproject.toml"), b"[project]");
    write_file(&with_pyproject.join(".venv/bin/python"), b"py");

    let with_reqs = tmp.path().join("py-reqs");
    write_file(&with_reqs.join("requirements.txt"), b"requests");
    write_file(&with_reqs.join("venv/lib/site.py"), b"x");

    let with_py_file = tmp.path().join("py-script");
    write_file(&with_py_file.join("main.py"), b"print('hi')");
    write_file(
        &with_py_file.join("__pycache__/main.cpython-312.pyc"),
        b"pyc",
    );
    write_file(&with_py_file.join(".pytest_cache/README.md"), b"cache");

    let invalid = tmp.path().join("not-python");
    write_file(&invalid.join("venv/file.txt"), b"keep");
    write_file(&invalid.join("__pycache__/file.txt"), b"keep");

    let report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(report.items.len(), 4);
    assert!(report
        .items
        .iter()
        .all(|i| i.ecosystem == Ecosystem::Python));
    assert!(report.items.iter().all(|i| i.project_root != invalid));
}

#[test]
fn detects_unity_artifacts_only_when_both_marker_dirs_exist() {
    let tmp = TempDir::new().expect("tempdir");

    let valid = tmp.path().join("unity-game");
    fs::create_dir_all(valid.join("Assets")).expect("assets");
    fs::create_dir_all(valid.join("ProjectSettings")).expect("settings");
    write_file(&valid.join("Library/cache.bin"), b"cache");
    write_file(&valid.join("Temp/tmp.bin"), b"tmp");

    let only_assets = tmp.path().join("only-assets");
    fs::create_dir_all(only_assets.join("Assets")).expect("assets");
    write_file(&only_assets.join("Library/book.txt"), b"keep");

    let only_settings = tmp.path().join("only-settings");
    fs::create_dir_all(only_settings.join("ProjectSettings")).expect("settings");
    write_file(&only_settings.join("Temp/data.txt"), b"keep");

    let report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(report.items.len(), 2);
    assert!(report.items.iter().all(|i| i.ecosystem == Ecosystem::Unity));
    assert!(report.items.iter().all(|i| i.project_root == valid));
}

#[test]
fn detects_java_artifacts_with_pom_or_gradle() {
    let tmp = TempDir::new().expect("tempdir");

    let maven = tmp.path().join("maven-app");
    write_file(&maven.join("pom.xml"), b"<project/>");
    write_file(&maven.join("build/out.jar"), b"jar");

    let gradle = tmp.path().join("gradle-app");
    write_file(&gradle.join("build.gradle.kts"), b"plugins {}");
    write_file(&gradle.join(".gradle/cache.bin"), b"cache");

    let invalid = tmp.path().join("not-java");
    write_file(&invalid.join("build/output.txt"), b"keep");

    let report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(report.items.len(), 2);
    assert!(report.items.iter().all(|i| i.ecosystem == Ecosystem::Java));
    assert!(report.items.iter().all(|i| i.project_root != invalid));
}

#[test]
fn prunes_nested_artifacts_and_includes_nested_size() {
    let tmp = TempDir::new().expect("tempdir");

    let proj = tmp.path().join("proj");
    write_file(&proj.join("package.json"), b"{}");
    let top_content = b"12345";
    let nested_content = b"abcdefghij";
    write_file(&proj.join("node_modules/top.js"), top_content);
    write_file(&proj.join("node_modules/nested/package.json"), b"{}");
    write_file(
        &proj.join("node_modules/nested/node_modules/deep.js"),
        nested_content,
    );

    let report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].path, proj.join("node_modules"));
    assert_eq!(
        report.items[0].size_bytes,
        (top_content.len() + b"{}".len() + nested_content.len()) as u64
    );
    assert_eq!(report.items[0].file_count, 3);
}

#[test]
fn filters_by_older_than_days() {
    let tmp = TempDir::new().expect("tempdir");

    let old_proj = tmp.path().join("old-proj");
    write_file(&old_proj.join("Cargo.toml"), b"[package]");
    let old_file_path = old_proj.join("target/old.bin");
    write_file(&old_file_path, b"old-artifact");
    let ten_days_ago = SystemTime::now() - Duration::from_secs(10 * 86_400);
    File::options()
        .write(true)
        .open(&old_file_path)
        .expect("open old file")
        .set_modified(ten_days_ago)
        .expect("set modified");

    let new_proj = tmp.path().join("new-proj");
    write_file(&new_proj.join("Cargo.toml"), b"[package]");
    write_file(&new_proj.join("target/new.bin"), b"new-artifact");

    let report = scan(
        tmp.path(),
        &ScanOptions {
            older_than_days: Some(5),
            ..ScanOptions::default()
        },
    )
    .expect("scan succeeds");

    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].path, old_proj.join("target"));
}

#[test]
fn returns_error_when_root_does_not_exist() {
    let tmp = TempDir::new().expect("tempdir");
    let missing = tmp.path().join("does-not-exist");

    let result = scan(&missing, &ScanOptions::default());
    assert!(matches!(result, Err(DustoffError::RootNotFound(_))));
}

#[test]
fn returns_error_when_root_is_a_file() {
    let tmp = TempDir::new().expect("tempdir");
    let file_path = tmp.path().join("not-a-dir.txt");
    write_file(&file_path, b"hello");

    let result = scan(&file_path, &ScanOptions::default());
    assert!(matches!(result, Err(DustoffError::RootNotDirectory(_))));
}

#[test]
fn handles_empty_root_directory() {
    let tmp = TempDir::new().expect("tempdir");

    let report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert!(report.items.is_empty());
    assert_eq!(report.total_size_bytes, 0);
    assert!(report.errors.is_empty());
}

#[test]
fn handles_root_with_only_unmarked_directories() {
    let tmp = TempDir::new().expect("tempdir");

    write_file(&tmp.path().join("node_modules/a.js"), b"js");
    write_file(&tmp.path().join("target/b.bin"), b"bin");
    write_file(&tmp.path().join(".venv/c.py"), b"py");
    write_file(&tmp.path().join("Library/d.dat"), b"dat");
    write_file(&tmp.path().join("build/e.jar"), b"jar");

    let report = scan(tmp.path(), &ScanOptions::default()).expect("scan succeeds");
    assert!(report.items.is_empty());
    assert_eq!(report.total_size_bytes, 0);
}

fn try_link_dir(original: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(original, link).is_ok()
    }
    #[cfg(windows)]
    {
        if std::os::windows::fs::symlink_dir(original, link).is_ok() {
            return true;
        }
        std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(original)
            .output()
            .is_ok_and(|output| output.status.success())
    }
}

#[test]
fn does_not_follow_directory_symlinks() {
    let scan_root = TempDir::new().expect("scan root tempdir");
    let external = TempDir::new().expect("external tempdir");

    // External real Rust project that must never be discovered via a link
    let ext_project = external.path().join("real-project");
    write_file(
        &ext_project.join("Cargo.toml"),
        b"[package]\nname = \"ext\"",
    );
    write_file(&ext_project.join("target/secret.bin"), b"do-not-scan");

    // Local Node project with a marker
    let local_proj = scan_root.path().join("proj");
    write_file(&local_proj.join("package.json"), b"{}");

    let linked_project = scan_root.path().join("linked-project");
    let linked_artifact = local_proj.join("node_modules");

    let linked_proj_ok = try_link_dir(&ext_project, &linked_project);
    let linked_art_ok = try_link_dir(&ext_project.join("target"), &linked_artifact);
    if !linked_proj_ok && !linked_art_ok {
        eprintln!("Skipping symlink test: OS denied creating directory symlinks/junctions");
        return;
    }

    let report = scan(scan_root.path(), &ScanOptions::default()).expect("scan succeeds");
    assert!(
        report.items.is_empty(),
        "expected no items through symlinks/junctions, found: {:?}",
        report.items
    );
    assert_eq!(report.total_size_bytes, 0);
}

#[test]
fn scans_fake_system_cache_directories_safely() {
    let tmp = TempDir::new().expect("tempdir");

    let valid_cache = tmp.path().join("cargo-cache");
    write_file(&valid_cache.join("crate.tar.gz"), b"0123456789");

    let empty_cache = tmp.path().join("empty-cache");
    fs::create_dir_all(&empty_cache).expect("create empty cache");

    let ignored_cache = tmp.path().join("ignored-cache");
    write_file(&ignored_cache.join("blob.bin"), b"ignored-data");

    let missing_cache = tmp.path().join("does-not-exist");

    let linked_cache = tmp.path().join("linked-cache");
    let has_link = try_link_dir(&valid_cache, &linked_cache);

    let mut candidates = vec![
        valid_cache.clone(),
        empty_cache,
        ignored_cache.clone(),
        missing_cache,
    ];
    if has_link {
        candidates.push(linked_cache);
    }

    let (items, errors) = scan_system_caches_in(&candidates, None, &[ignored_cache], |_| {});
    assert!(errors.is_empty());
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].ecosystem, Ecosystem::SystemCache);
    assert_eq!(items[0].path, valid_cache);
    assert_eq!(items[0].size_bytes, 10);
    assert_eq!(items[0].file_count, 1);
}

#[test]
fn scan_cancellable_stops_immediately_when_cancelled() {
    let tmp = TempDir::new().expect("tempdir");
    let proj = tmp.path().join("rust-app");
    write_file(&proj.join("Cargo.toml"), b"[package]\nname = \"demo\"");
    write_file(&proj.join("target/debug/app"), b"binarydata");

    let cancel = AtomicBool::new(true);
    let report = scan_cancellable(tmp.path(), &ScanOptions::default(), &cancel, |_| {
        panic!("callback should not fire when already cancelled");
    })
    .expect("cancelled scan returns cleanly");

    assert!(report.items.is_empty());
    assert_eq!(report.total_size_bytes, 0);
}
