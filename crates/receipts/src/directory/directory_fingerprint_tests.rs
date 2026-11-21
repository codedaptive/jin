use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use tempfile::TempDir;

use super::directory_fingerprint;

/// SHA-256 of empty input.
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

fn put(repo: &Path, relative: &str, bytes: &[u8], mtime_seconds: u64) {
    let path = repo.join("validation/tensile").join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, bytes).unwrap();
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(mtime_seconds))
        .unwrap();
}

#[test]
fn no_directory_is_the_hash_of_empty_input() {
    let repo = TempDir::new().unwrap();
    assert_eq!(directory_fingerprint(repo.path()), EMPTY);
}

#[test]
fn one_file_hashes_its_path_length_and_mtime() {
    let repo = TempDir::new().unwrap();
    put(repo.path(), "unit/a.json", b"xy", 5);
    // `printf '%s\0%s\0%s\n' unit/a.json 2 5000000000 | shasum -a 256`
    assert_eq!(
        directory_fingerprint(repo.path()),
        "137a40ddebf6feec5d0a0f2581741644848102607eadff8a34eb4a499274c518"
    );
}

#[test]
fn adding_a_file_changes_it_and_removing_it_changes_it_back() {
    let repo = TempDir::new().unwrap();
    put(repo.path(), "unit/a.json", b"xy", 5);
    let before = directory_fingerprint(repo.path());
    put(repo.path(), "unit/b.json", b"z", 5);
    let added = directory_fingerprint(repo.path());
    assert_ne!(added, before);
    fs::remove_file(repo.path().join("validation/tensile/unit/b.json")).unwrap();
    assert_eq!(directory_fingerprint(repo.path()), before);
}

#[test]
fn an_edit_of_the_same_length_with_a_new_mtime_changes_it() {
    let repo = TempDir::new().unwrap();
    put(repo.path(), "unit/a.json", b"xy", 5);
    let before = directory_fingerprint(repo.path());
    put(repo.path(), "unit/a.json", b"zw", 6);
    assert_ne!(directory_fingerprint(repo.path()), before);
}

#[test]
fn a_file_outside_the_directory_does_not_change_it() {
    let repo = TempDir::new().unwrap();
    put(repo.path(), "unit/a.json", b"xy", 5);
    let before = directory_fingerprint(repo.path());
    fs::write(repo.path().join("README"), b"elsewhere").unwrap();
    fs::create_dir_all(repo.path().join(".tensile")).unwrap();
    fs::write(repo.path().join(".tensile/index.json"), b"{}").unwrap();
    assert_eq!(directory_fingerprint(repo.path()), before);
}
