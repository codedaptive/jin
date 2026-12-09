#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;

use receipts::{check_dir, code_hash, open_store, read_test_list, CoverEntry, CoverRules, EntryContent, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;
use crate::support::receipt;

fn list_entries(root: &Path, directory: &Path, entries: &mut Vec<CoverEntry>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let metadata = fs::symlink_metadata(&path).unwrap();
        if metadata.is_dir() {
            list_entries(root, &path, entries);
            continue;
        }
        let content = if metadata.file_type().is_symlink() {
            EntryContent::Link { target: fs::read_link(&path).unwrap().to_str().unwrap().to_owned() }
        } else {
            EntryContent::file(metadata.permissions().mode() & 0o111 != 0, fs::read(&path).unwrap())
        };
        entries.push(CoverEntry { path: path.strip_prefix(root).unwrap().to_str().unwrap().to_owned(), content });
    }
}

fn hash_tree(root: &Path, rules: &CoverRules) -> String {
    let mut entries = Vec::new();
    list_entries(root, root, &mut entries);
    code_hash(&entries, rules)
}

#[test]
fn publishing_receipt_does_not_change_cover_but_file_mode_and_content_do() {
    let repo = TempDir::new().unwrap();
    let root = repo.path();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("src/main.rs"), b"original").unwrap();
    fs::write(root.join("script.sh"), b"#!/bin/sh\n").unwrap();
    fs::set_permissions(root.join("script.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    symlink("src/main.rs", root.join("source-link")).unwrap();
    let rules = CoverRules::default();
    let original = hash_tree(root, &rules);

    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut store = open_store(root).unwrap();
    let (sealed, published) = publish_fixture(&mut store, &sealed, &names, scope, b"log", &json!({})).unwrap();
    assert!(published.shared);
    assert!(root.join(".jin").is_dir());
    assert!(check_dir(root, "unit").join(format!("{}.json", sealed.receipt.id)).is_file());
    assert_eq!(read_test_list(root, "unit", &sealed.receipt.tests.list), Some(names));
    assert_eq!(hash_tree(root, &rules), original);

    fs::set_permissions(root.join("script.sh"), fs::Permissions::from_mode(0o644)).unwrap();
    let changed_mode = hash_tree(root, &rules);
    assert_ne!(changed_mode, original);
    fs::write(root.join("src/main.rs"), b"edited").unwrap();
    let changed_content = hash_tree(root, &rules);
    assert_ne!(changed_content, changed_mode);
    assert_ne!(changed_content, original);
}
