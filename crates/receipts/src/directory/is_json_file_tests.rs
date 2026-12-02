use std::fs;

use tempfile::TempDir;

use super::is_json_file;

fn file(root: &TempDir, name: &str) -> std::path::PathBuf {
    let path = root.path().join(name);
    fs::write(&path, b"{}").unwrap();
    path
}

#[test]
fn a_json_file_is_read() {
    let root = TempDir::new().unwrap();
    assert!(is_json_file(&file(&root, "0123456789abcdef.json")));
}

#[test]
fn test_lists_dotfiles_and_signatures_are_not() {
    let root = TempDir::new().unwrap();
    for name in ["tests-0011.txt", ".hidden.json", "a.json.minisig", "notes.md"] {
        assert!(!is_json_file(&file(&root, name)), "{name}");
    }
}

#[test]
fn a_folder_named_like_json_is_not() {
    let root = TempDir::new().unwrap();
    let folder = root.path().join("x.json");
    fs::create_dir(&folder).unwrap();
    assert!(!is_json_file(&folder));
}

#[test]
fn a_missing_file_is_not() {
    let root = TempDir::new().unwrap();
    assert!(!is_json_file(&root.path().join("gone.json")));
}
