use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use tempfile::TempDir;

use dustoff_storagefixer::core::duplicates::{
    find_duplicates, find_duplicates_cancellable, DuplicateOptions,
};

fn write_bytes(path: &Path, data: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    let mut file = File::create(path).expect("create file");
    file.write_all(data).expect("write data");
}

#[test]
fn finds_identical_files_and_ignores_same_size_different_content() {
    let tmp = TempDir::new().expect("tempdir");

    // 3 identical files (8 KB each) -> 1 duplicate group with 2 extra copies
    let identical = vec![b'A'; 8_192];
    write_bytes(&tmp.path().join("dir1/copy1.bin"), &identical);
    write_bytes(&tmp.path().join("dir2/copy2.bin"), &identical);
    write_bytes(&tmp.path().join("copy3.bin"), &identical);

    // 2 same-size files differing in the first 4 KB -> filtered in stage 2
    let mut diff_early_1 = vec![b'B'; 8_192];
    let mut diff_early_2 = vec![b'B'; 8_192];
    diff_early_1[10] = b'X';
    diff_early_2[10] = b'Y';
    write_bytes(&tmp.path().join("early1.bin"), &diff_early_1);
    write_bytes(&tmp.path().join("early2.bin"), &diff_early_2);

    // 2 same-size files identical in first 4 KB but differing after 4 KB -> filtered in stage 3
    let mut diff_late_1 = vec![b'C'; 8_192];
    let mut diff_late_2 = vec![b'C'; 8_192];
    diff_late_1[6_000] = b'1';
    diff_late_2[6_000] = b'2';
    write_bytes(&tmp.path().join("late1.bin"), &diff_late_1);
    write_bytes(&tmp.path().join("late2.bin"), &diff_late_2);

    // Files below min_size_bytes -> ignored
    write_bytes(&tmp.path().join("tiny1.txt"), b"same");
    write_bytes(&tmp.path().join("tiny2.txt"), b"same");

    let report = find_duplicates(
        tmp.path(),
        &DuplicateOptions {
            min_size_bytes: 1_024,
            ignore_paths: Vec::new(),
        },
    )
    .expect("duplicate scan succeeds");

    assert_eq!(report.error_count, 0);
    assert_eq!(report.groups.len(), 1);
    assert_eq!(report.total_duplicate_files, 2);
    assert_eq!(report.total_wasted_bytes, 16_384);
    assert_eq!(report.groups[0].file_size, 8_192);
    assert_eq!(report.groups[0].wasted_bytes, 16_384);
    assert_eq!(report.groups[0].files.len(), 3);
}

#[test]
fn find_duplicates_cancellable_stops_immediately_when_cancelled() {
    let tmp = TempDir::new().expect("tempdir");
    let data = vec![b'Z'; 4_096];
    write_bytes(&tmp.path().join("a.bin"), &data);
    write_bytes(&tmp.path().join("b.bin"), &data);

    let cancel = AtomicBool::new(true);
    let report = find_duplicates_cancellable(
        tmp.path(),
        &DuplicateOptions {
            min_size_bytes: 1,
            ignore_paths: Vec::new(),
        },
        &cancel,
    )
    .expect("cancelled scan returns cleanly");

    assert!(report.groups.is_empty());
    assert_eq!(report.total_wasted_bytes, 0);
    assert_eq!(report.total_duplicate_files, 0);
}
