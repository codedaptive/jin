use std::fs;

use tempfile::TempDir;

use super::super::open_store;

#[test]
fn test_times_rejects_invalid_ids_and_missing_or_invalid_files() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    fs::write(repo.path().join(".jin/x.times.json"), b"[]").unwrap();
    fs::write(repo.path().join(".jin/results/0123456789abcdef.times.json"), b"not json").unwrap();
    for (case, id) in [
        ("malformed id", "../x"),
        ("unknown id", "fedcba9876543210"),
        ("invalid JSON", "0123456789abcdef"),
    ] {
        assert_eq!(store.test_times(id), None, "{case}");
    }
}
