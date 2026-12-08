use std::fs::{self, OpenOptions};
use std::io::Write;

use tempfile::TempDir;

use super::stamp_of;

#[test]
fn a_files_stamp_holds_its_length_and_none_when_it_is_missing() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("r.json");
    assert_eq!(stamp_of(&path), None);
    fs::write(&path, "hello").unwrap();
    if cfg!(unix) {
        assert_eq!(stamp_of(&path).map(|stamp| stamp.size), Some(5));
    }
}

#[cfg(unix)]
#[test]
fn a_same_size_rewrite_with_its_modification_time_put_back_changes_the_stamp() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("r.json");
    fs::write(&path, "hello").unwrap();
    let before = stamp_of(&path).unwrap();
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    let mut file = OpenOptions::new().write(true).truncate(true).open(&path).unwrap();
    file.write_all(b"world").unwrap();
    file.set_modified(modified).unwrap();
    drop(file);
    let after = stamp_of(&path).unwrap();
    assert_eq!((after.size, after.mtime_ns), (before.size, before.mtime_ns));
    assert_ne!(after, before);
}
