use std::fs;

use tempfile::TempDir;

use super::write_atomic;

#[test]
fn the_bytes_land_at_the_target_and_its_parent_is_made() {
    let root = TempDir::new().unwrap();
    let scratch = root.path().join("tmp");
    let target = root.path().join("a/b/c.json");
    write_atomic(&target, b"{\"x\":1}", &scratch).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"{\"x\":1}");
}

#[test]
fn nothing_is_left_in_the_scratch_folder_after_a_write() {
    let root = TempDir::new().unwrap();
    let scratch = root.path().join("tmp");
    write_atomic(&root.path().join("one.txt"), b"one", &scratch).unwrap();
    write_atomic(&root.path().join("two.txt"), b"two", &scratch).unwrap();
    assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
}

#[test]
fn a_second_write_replaces_the_whole_content() {
    let root = TempDir::new().unwrap();
    let scratch = root.path().join("tmp");
    let target = root.path().join("t.txt");
    write_atomic(&target, b"a longer first text", &scratch).unwrap();
    write_atomic(&target, b"short", &scratch).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"short");
}

#[test]
fn a_write_that_cannot_be_renamed_leaves_the_target_as_it_was_and_no_temporary_file() {
    let root = TempDir::new().unwrap();
    let scratch = root.path().join("tmp");
    let target = root.path().join("busy");
    fs::create_dir_all(target.join("inside")).unwrap();
    assert!(write_atomic(&target, b"new", &scratch).is_err());
    assert!(target.join("inside").is_dir());
    assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
}
