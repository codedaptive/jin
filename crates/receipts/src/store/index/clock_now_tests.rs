use std::fs;
use std::time::UNIX_EPOCH;

use tempfile::TempDir;

use super::clock_now;

#[test]
fn clock_now_is_at_or_after_a_file_written_before_it_and_leaves_nothing() {
    let base = TempDir::new().unwrap();
    let before = base.path().join("before.json");
    fs::write(&before, b"{}").unwrap();
    let written = fs::metadata(&before).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_nanos();

    let now = clock_now(base.path()).unwrap();

    assert!(now >= i128::try_from(written).unwrap(), "now {now}, earlier file {written}");
    assert_eq!(fs::read_dir(base.path().join("tmp")).unwrap().count(), 0, "probe removed");
}

#[test]
fn clock_now_without_a_writable_store_is_none() {
    let dir = TempDir::new().unwrap();
    let base = dir.path().join("a file");
    fs::write(&base, "").unwrap();
    assert_eq!(clock_now(&base), None);
}
