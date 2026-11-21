use tempfile::TempDir;

use super::open_store;

#[test]
fn the_lock_is_dot_tensile_lock() {
    let repo = TempDir::new().unwrap();
    assert_eq!(open_store(repo.path()).unwrap().lock_path(), repo.path().join(".tensile/lock"));
}
