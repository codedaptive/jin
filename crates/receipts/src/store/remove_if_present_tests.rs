use std::fs;

use tempfile::TempDir;

use super::remove_if_present;

#[test]
fn a_file_is_removed() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("f");
    fs::write(&path, b"x").unwrap();
    remove_if_present(&path).unwrap();
    assert!(!path.exists());
}

#[test]
fn a_missing_file_is_not_an_error() {
    let root = TempDir::new().unwrap();
    assert!(remove_if_present(&root.path().join("gone")).is_ok());
}

#[test]
fn a_folder_is_an_error_and_stays() {
    let root = TempDir::new().unwrap();
    let folder = root.path().join("d");
    fs::create_dir(&folder).unwrap();
    assert!(remove_if_present(&folder).is_err());
    assert!(folder.is_dir());
}
