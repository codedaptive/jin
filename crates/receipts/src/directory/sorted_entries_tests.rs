use std::fs;

use tempfile::TempDir;

use super::sorted_entries;

#[test]
fn a_missing_folder_has_no_entries() {
    let root = TempDir::new().unwrap();
    assert!(sorted_entries(&root.path().join("absent")).is_empty());
}

#[test]
fn entries_come_back_sorted_by_name_as_full_paths() {
    let root = TempDir::new().unwrap();
    for name in ["b.txt", "a.txt", "c"] {
        fs::write(root.path().join(name), b"").unwrap();
    }
    let expected: Vec<_> = ["a.txt", "b.txt", "c"].iter().map(|name| root.path().join(name)).collect();
    assert_eq!(sorted_entries(root.path()), expected);
}
