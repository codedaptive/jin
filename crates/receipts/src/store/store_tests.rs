use tempfile::TempDir;

use super::open_store;

#[test]
fn a_store_sits_in_dot_tensile_at_the_top_of_the_folder() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    assert_eq!(store.root, repo.path());
    assert_eq!(store.base, repo.path().join(".tensile"));
}
