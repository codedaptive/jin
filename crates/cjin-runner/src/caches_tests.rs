use super::caches;
use std::{fs, time::{Duration, UNIX_EPOCH}};

#[test]
fn lists_only_marked_commit_folders_by_marker_time() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cache");
    assert!(caches(&root).is_empty());
    let old = UNIX_EPOCH + Duration::from_secs(1_600_000_000);
    let new = old + Duration::from_secs(100);
    for (name, stamp) in [("f".repeat(40), old), ("01".repeat(32), new), ("A".repeat(40), new),
                          ("e".repeat(39), new), ("g".repeat(64), new)] {
        let path = root.join(name);
        fs::create_dir_all(&path).unwrap();
        fs::File::create(path.join(".cjin-origin")).unwrap().set_modified(stamp).unwrap();
    }
    fs::create_dir(root.join("b".repeat(40))).unwrap();
    assert_eq!(caches(&root), [("01".repeat(32), new), ("f".repeat(40), old)]);
}
