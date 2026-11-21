use std::fs;

use tempfile::TempDir;

use super::read_test_list;

#[test]
fn a_list_reads_back_one_name_per_line() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/tensile/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("tests-ab12.txt"), "suite::one\nsuite::two\n").unwrap();
    assert_eq!(
        read_test_list(repo.path(), "unit", "ab12"),
        Some(vec!["suite::one".to_owned(), "suite::two".to_owned()])
    );
}

#[test]
fn a_missing_list_is_none() {
    let repo = TempDir::new().unwrap();
    assert_eq!(read_test_list(repo.path(), "unit", "ab12"), None);
}

#[test]
fn another_checks_list_is_not_read() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/tensile/lint");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("tests-ab12.txt"), "x\n").unwrap();
    assert_eq!(read_test_list(repo.path(), "unit", "ab12"), None);
}
