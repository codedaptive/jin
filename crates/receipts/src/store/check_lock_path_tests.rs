use receipts::{check_folder_name, open_store};
use tempfile::TempDir;

#[test]
fn check_lock_paths_use_check_folder_names() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    let locks = repo.path().join(".jin/locks");
    assert!(locks.is_dir());
    for (id, folder) in [("unit", "unit".to_owned()), ("cargo test --workspace", check_folder_name("cargo test --workspace"))] {
        assert_eq!(store.check_lock_path(id), locks.join(folder), "{id}");
    }
}
