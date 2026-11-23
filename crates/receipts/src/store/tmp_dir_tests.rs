use tempfile::TempDir;

use super::open_store;

#[test]
fn the_tmp_dir_is_dot_tensile_tmp() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    assert_eq!(store.tmp_dir(), repo.path().join(".tensile/tmp"));
    assert!(store.tmp_dir().is_dir());
}
