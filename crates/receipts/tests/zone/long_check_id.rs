use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use receipts::{
    check_folder_name, current_platform, key_of, open_store, read_test_list, seal_receipt_built,
    test_list_hash, test_list_text, RunScope, SealedReceipt, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;
use crate::support::receipt;

fn named_receipt(check_id: &str, started_ms: u64) -> (SealedReceipt, Vec<String>) {
    let (sealed, _, names) = receipt(RunScope::Whole, &current_platform(), started_ms, Verdict::Proven);
    let mut value = sealed.receipt;
    value.check.id = check_id.to_owned();
    (seal_receipt_built(value, "test-build"), names)
}

fn only_folder(parent: &Path) -> PathBuf {
    let entries: Vec<_> = fs::read_dir(parent).unwrap().map(|entry| entry.unwrap().path()).collect();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].is_dir());
    entries[0].clone()
}

fn move_to_raw_name(parent: &Path, check_id: &str) -> PathBuf {
    let existing = only_folder(parent);
    let raw = parent.join(check_id);
    if existing != raw {
        fs::rename(existing, &raw).unwrap();
    }
    raw
}

#[test]
fn long_check_id_publish_share_and_reopen() {
    let repo = TempDir::new().unwrap();
    let prefix = "cargo test --workspace --manifest-path crates/x/Cargo.toml ";
    let check_id = format!("{}{}", prefix, "x".repeat(300 - prefix.len()));
    let (sealed, names) = named_receipt(&check_id, 100);
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, published) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"log", &json!({})).unwrap();
    assert!(published.shared);
    drop(store);

    let store = open_store(repo.path()).unwrap();
    assert!(store.receipts(&check_id).iter().any(|item| item.receipt.id == sealed.receipt.id && item.in_directory));
    assert_eq!(store.full_receipt(&sealed.receipt.id).unwrap().receipt.id, sealed.receipt.id);
    assert_eq!(read_test_list(repo.path(), &check_id, &sealed.receipt.tests.list), Some(names));
    for parent in ["validation/jin", ".jin/receipts"] {
        let folder = only_folder(&repo.path().join(parent));
        let name = folder.file_name().unwrap().to_str().unwrap();
        assert_eq!(name, check_folder_name(&check_id));
    }
}

#[test]
fn long_check_id_finds_old_store_folder() {
    let repo = TempDir::new().unwrap();
    let (sealed, names) = named_receipt("cargo test", 100);
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, published) = publish_fixture(&mut store, &sealed, &names, RunScope::NoCheckFile, b"", &json!({})).unwrap();
    assert!(!published.shared);
    drop(store);

    let raw = move_to_raw_name(&repo.path().join(".jin/receipts"), "cargo test");
    assert!(raw.join(format!("{}.scope", sealed.receipt.id)).is_file());
    fs::remove_file(repo.path().join(".jin/index.json")).unwrap();
    let store = open_store(repo.path()).unwrap();
    assert_eq!(store.full_receipt(&sealed.receipt.id).unwrap().receipt.id, sealed.receipt.id);
}

fn legacy_shared_receipt() -> (TempDir, PathBuf, SealedReceipt, Vec<String>) {
    let repo = TempDir::new().unwrap();
    let (old, names) = named_receipt("Unit", 100);
    let mut store = open_store(repo.path()).unwrap();
    let (old, published) = publish_fixture(&mut store, &old, &names, RunScope::Whole, b"", &json!({})).unwrap();
    assert!(published.shared);
    drop(store);
    let raw = move_to_raw_name(&repo.path().join("validation/jin"), "Unit");
    (repo, raw, old, names)
}

fn newer_with_different_list() -> (SealedReceipt, Vec<String>) {
    let (sealed, _) = named_receipt("Unit", 200);
    let names = vec!["suite::new".to_owned()];
    let mut value = sealed.receipt;
    value.tests.list = test_list_hash(&names);
    (seal_receipt_built(value, "test-build"), names)
}

#[test]
fn long_check_id_finds_old_shared_receipt_and_list() {
    let (repo, _, old, names) = legacy_shared_receipt();
    let store = open_store(repo.path()).unwrap();
    assert_eq!(store.full_receipt(&old.receipt.id).unwrap().receipt.id, old.receipt.id);
    assert_eq!(read_test_list(repo.path(), "Unit", &old.receipt.tests.list), Some(names));
}

#[test]
fn long_check_id_publish_keeps_same_key_shared_receipt_and_list() {
    let (repo, raw, old, _) = legacy_shared_receipt();
    let old_file = raw.join(format!("{}.json", old.receipt.id));
    let old_list = raw.join(format!("tests-{}.txt", old.receipt.tests.list));
    assert!(old_file.is_file());
    assert!(old_list.is_file());
    let (new, names) = newer_with_different_list();
    let mut store = open_store(repo.path()).unwrap();
    let (new, published) = publish_fixture(&mut store, &new, &names, RunScope::Whole, b"", &json!({})).unwrap();
    assert!(published.shared);
    assert!(old_file.exists());
    assert!(old_list.exists());
    assert_eq!(store.full_receipt(&new.receipt.id).unwrap().receipt.id, new.receipt.id);
}

#[test]
fn long_check_id_keeps_agreeing_old_shared_receipt_and_list() {
    let (repo, raw, old, _) = legacy_shared_receipt();
    let old_file = raw.join(format!("{}.json", old.receipt.id));
    let old_list = raw.join(format!("tests-{}.txt", old.receipt.tests.list));
    let (new, names) = newer_with_different_list();
    fs::write(raw.join(format!("{}.json", new.receipt.id)), &new.text).unwrap();
    fs::write(raw.join(format!("tests-{}.txt", new.receipt.tests.list)), test_list_text(&names)).unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let removed = store.remove_agreeing_locked_parallel("Unit", &key_of(&old.receipt), false, Duration::from_millis(10), &mut |_| {}).unwrap();
    assert!(removed.is_empty());
    assert!(old_file.exists());
    assert!(old_list.exists());
    assert_eq!(store.full_receipt(&new.receipt.id).unwrap().receipt.id, new.receipt.id);
}
