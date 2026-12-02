use std::fs;

use tempfile::TempDir;

use super::{check_folder_name, read_test_list};

#[test]
fn a_list_reads_back_one_name_per_line() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("tests-ab12.txt"), "suite::one\nsuite::two\n").unwrap();
    assert_eq!(
        read_test_list(repo.path(), "unit", "ab12"),
        Some(vec!["suite::one".to_owned(), "suite::two".to_owned()])
    );
}

#[test]
fn a_non_utf8_hashed_list_does_not_fall_back_to_legacy() {
    let repo = TempDir::new().unwrap();
    let root = repo.path().join("validation/jin");
    let hashed = root.join(check_folder_name("cargo test"));
    let legacy = root.join("cargo test");
    fs::create_dir_all(&hashed).unwrap();
    fs::create_dir_all(&legacy).unwrap();
    fs::write(hashed.join("tests-ab12.txt"), b"suite::one\n\xff").unwrap();
    fs::write(legacy.join("tests-ab12.txt"), "suite::one\nsuite::two\n").unwrap();
    assert_eq!(read_test_list(repo.path(), "cargo test", "ab12"), None);
}

#[test]
fn a_missing_list_is_none() {
    let repo = TempDir::new().unwrap();
    assert_eq!(read_test_list(repo.path(), "unit", "ab12"), None);
}

#[test]
fn another_checks_list_is_not_read() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/jin/lint");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("tests-ab12.txt"), "x\n").unwrap();
    assert_eq!(read_test_list(repo.path(), "unit", "ab12"), None);
}
