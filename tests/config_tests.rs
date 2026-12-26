use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use dustoff_storagefixer::core::cleaner::clean_artifacts_with_rules;
use dustoff_storagefixer::core::config::{
    load_config_from_file, load_config_with_search_dirs, resolve_older_than, resolve_scan_root,
    save_config, CustomRule, DustoffConfig,
};
use dustoff_storagefixer::core::scanner::scan;
use dustoff_storagefixer::core::types::{DeleteMode, DustoffError, Ecosystem, ScanOptions};

fn write_file(path: &Path, content: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    let mut file = File::create(path).expect("create file");
    file.write_all(content).expect("write file");
}

#[test]
fn parses_valid_toml_config() {
    let tmp = TempDir::new().expect("tempdir");
    let cfg_path = tmp.path().join(".dustoff.toml");
    let toml_text = r#"
default_path = "C:/dev"
ignore_paths = ["C:/dev/keep-me"]
min_age_days = 14

[[custom_rules]]
name = "Go"
target_dirs = ["vendor"]
project_markers = ["go.mod"]
"#;
    write_file(&cfg_path, toml_text.as_bytes());

    let cfg = load_config_from_file(&cfg_path).expect("valid config parses");
    assert_eq!(cfg.default_path, Some(PathBuf::from("C:/dev")));
    assert_eq!(cfg.ignore_paths, vec![PathBuf::from("C:/dev/keep-me")]);
    assert_eq!(cfg.min_age_days, Some(14));
    assert_eq!(cfg.custom_rules.len(), 1);
    assert_eq!(cfg.custom_rules[0].name, "Go");
    assert_eq!(cfg.custom_rules[0].target_dirs, vec!["vendor"]);
    assert_eq!(cfg.custom_rules[0].project_markers, vec!["go.mod"]);
}

#[test]
fn missing_default_config_returns_defaults_without_error() {
    let cwd = TempDir::new().expect("cwd");
    let user_cfg = TempDir::new().expect("user config");

    let cfg = load_config_with_search_dirs(None, cwd.path(), Some(user_cfg.path()))
        .expect("missing config uses defaults");
    assert_eq!(cfg, DustoffConfig::default());
}

#[test]
fn malformed_toml_returns_config_parse_error() {
    let tmp = TempDir::new().expect("tempdir");
    let cfg_path = tmp.path().join("broken.toml");
    write_file(&cfg_path, b"default_path = [invalid");

    let result = load_config_from_file(&cfg_path);
    assert!(matches!(result, Err(DustoffError::ConfigParse { .. })));
}

#[test]
fn missing_explicit_config_returns_not_found() {
    let tmp = TempDir::new().expect("tempdir");
    let missing = tmp.path().join("no-such-config.toml");

    let result = load_config_with_search_dirs(Some(&missing), tmp.path(), None);
    assert!(matches!(result, Err(DustoffError::ConfigNotFound(_))));
}

#[test]
fn resolves_scan_root_and_age_with_expected_priority() {
    let cfg = DustoffConfig {
        default_path: Some(PathBuf::from("/from-config")),
        min_age_days: Some(30),
        ..DustoffConfig::default()
    };

    // CLI overrides config
    assert_eq!(
        resolve_scan_root(Some(Path::new("/from-cli")), &cfg),
        PathBuf::from("/from-cli")
    );
    assert_eq!(resolve_older_than(Some(7), &cfg), Some(7));

    // Config used when CLI omits value
    assert_eq!(resolve_scan_root(None, &cfg), PathBuf::from("/from-config"));
    assert_eq!(resolve_older_than(None, &cfg), Some(30));

    // Falls back to '.' when both CLI and config omit path
    let empty_cfg = DustoffConfig::default();
    assert_eq!(resolve_scan_root(None, &empty_cfg), PathBuf::from("."));
    assert_eq!(resolve_older_than(None, &empty_cfg), None);
}

#[test]
fn scan_respects_ignore_paths() {
    let tmp = TempDir::new().expect("tempdir");

    let keep_proj = tmp.path().join("keep");
    write_file(&keep_proj.join("package.json"), b"{}");
    write_file(&keep_proj.join("node_modules/a.js"), b"keep");

    let clean_proj = tmp.path().join("clean");
    write_file(&clean_proj.join("package.json"), b"{}");
    write_file(&clean_proj.join("node_modules/b.js"), b"clean");

    let report = scan(
        tmp.path(),
        &ScanOptions {
            ignore_paths: vec![keep_proj],
            ..ScanOptions::default()
        },
    )
    .expect("scan succeeds");

    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].path, clean_proj.join("node_modules"));
}

#[test]
fn custom_rules_detect_and_clean_only_with_marker() {
    let tmp = TempDir::new().expect("tempdir");

    let valid_proj = tmp.path().join("go-app");
    let marker = valid_proj.join("go.mod");
    let vendor = valid_proj.join("vendor");
    write_file(&marker, b"module example.com/app");
    write_file(&vendor.join("dep.go"), b"package dep");

    let invalid_proj = tmp.path().join("not-go");
    write_file(&invalid_proj.join("vendor/file.txt"), b"keep me");

    let custom_rules = vec![CustomRule {
        name: "Go".to_string(),
        target_dirs: vec!["vendor".to_string()],
        project_markers: vec!["go.mod".to_string()],
    }];

    let report = scan(
        tmp.path(),
        &ScanOptions {
            custom_rules: custom_rules.clone(),
            ..ScanOptions::default()
        },
    )
    .expect("scan succeeds");

    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].ecosystem, Ecosystem::Custom);
    assert_eq!(report.items[0].path, vendor);

    let delete_report =
        clean_artifacts_with_rules(&report.items, DeleteMode::Permanent, &custom_rules);
    assert_eq!(delete_report.deleted_items.len(), 1);
    assert!(delete_report.failed_items.is_empty());
    assert!(!vendor.exists());
    assert!(marker.exists());
    assert!(invalid_proj.join("vendor/file.txt").exists());
}

#[test]
fn save_and_load_config_round_trip() {
    let tmp = TempDir::new().expect("tempdir");
    let nested_path = tmp.path().join("nested/dir/dustoff.toml");

    let original = DustoffConfig {
        default_path: Some(PathBuf::from("C:/dev")),
        ignore_paths: vec![PathBuf::from("C:/dev/archive")],
        min_age_days: Some(21),
        custom_rules: vec![CustomRule {
            name: "Go".to_string(),
            target_dirs: vec!["vendor".to_string()],
            project_markers: vec!["go.mod".to_string()],
        }],
    };

    let saved_path = save_config(&original, Some(&nested_path)).expect("save succeeds");
    assert_eq!(saved_path, nested_path);
    assert!(nested_path.is_file());

    let loaded = load_config_from_file(&nested_path).expect("load succeeds");
    assert_eq!(loaded, original);
}
