// codechi:test zit
use super::original_hash::original_hash;
use std::fs::{self, File};

#[test]
fn a_run_reuses_the_hash_for_the_same_open_file_across_hard_links() {
    let tmp = super::common::TempDir::new();
    let image = tmp.path("image");
    let alias = tmp.path("alias");
    fs::write(&image, b"original").unwrap();
    fs::hard_link(&image, &alias).unwrap();
    let first = original_hash(&mut File::open(image).unwrap(), &tmp.0).unwrap();
    assert!(first.1.is_some());
    let again = original_hash(&mut File::open(alias).unwrap(), &tmp.0).unwrap();
    assert_eq!(again, (first.0, None));
}

#[test]
fn the_next_run_rehashes_even_if_file_identity_did_not_change() {
    let first = super::common::TempDir::new();
    let second = super::common::TempDir::new();
    let path = first.path("image");
    fs::write(&path, b"original").unwrap();
    original_hash(&mut File::open(&path).unwrap(), &first.0).unwrap();
    let again = original_hash(&mut File::open(&path).unwrap(), &second.0).unwrap();
    assert!(again.1.is_some());
}

#[test]
fn a_new_inode_with_the_same_size_and_mtime_misses_the_cache() {
    let tmp = super::common::TempDir::new();
    let path = tmp.path("image");
    fs::write(&path, b"before").unwrap();
    let mtime = path.metadata().unwrap().modified().unwrap();
    let first = original_hash(&mut File::open(&path).unwrap(), &tmp.0).unwrap();
    let stage = tmp.path("new");
    fs::write(&stage, b"after!").unwrap();
    File::options().write(true).open(&stage).unwrap().set_modified(mtime).unwrap();
    fs::rename(stage, &path).unwrap();
    let next = original_hash(&mut File::open(&path).unwrap(), &tmp.0).unwrap();
    assert_ne!(next.0, first.0);
}

fn rewrite_in_place(replacement: &[u8], delta: std::time::Duration) {
    let tmp = super::common::TempDir::new();
    let path = tmp.path("image");
    fs::write(&path, b"before").unwrap();
    let mtime = path.metadata().unwrap().modified().unwrap();
    let first = original_hash(&mut File::open(&path).unwrap(), &tmp.0).unwrap();
    fs::write(&path, replacement).unwrap();
    File::options().write(true).open(&path).unwrap().set_modified(mtime + delta).unwrap();
    let second = original_hash(&mut File::open(&path).unwrap(), &tmp.0).unwrap();
    assert_ne!(first.0, second.0);
}

#[test]
fn a_size_change_misses_even_with_the_original_mtime() {
    rewrite_in_place(b"longer than before", std::time::Duration::ZERO);
}

#[test]
fn a_fractional_mtime_change_misses_at_the_same_size() {
    rewrite_in_place(b"after!", std::time::Duration::from_millis(1));
}
