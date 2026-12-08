use std::fs;

use receipts::{
    check_dir, check_folder_name, current_platform, legacy_check_folder, open_store,
    seal_receipt_built, test_list_name, RunScope, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;
use crate::support::receipt;

#[test]
fn public_folder_helpers_shared_and_legacy() {
    let repo = TempDir::new().unwrap();
    let id = "cargo test";
    let (sealed, _, names) = receipt(RunScope::Whole, &current_platform(), 100, Verdict::Proven);
    let mut value = sealed.receipt;
    value.check.id = id.to_owned();
    let sealed = seal_receipt_built(value, "test-build");
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, published) = publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"log", &json!({})).unwrap();
    assert!(published.shared);
    let stored = store.receipts(id).into_iter().find(|item| item.in_directory).unwrap();
    let shared = repo.path().join("validation/jin").join(check_folder_name(id));
    assert_eq!(store.receipt_folder(&stored), shared);
    let list_name = test_list_name(&sealed.receipt.tests.list);
    assert!(shared.join(list_name).is_file());
    drop(store);

    let raw = repo.path().join("validation/jin/cargo test");
    fs::rename(&shared, &raw).unwrap();
    let store = open_store(repo.path()).unwrap();
    let stored = store.receipts(id).into_iter().find(|item| item.in_directory).unwrap();
    assert_eq!(store.receipt_folder(&stored), raw);
    drop(store);

    let file = format!("{}.json", sealed.receipt.id);
    fs::create_dir_all(&shared).unwrap();
    fs::copy(raw.join(&file), shared.join(&file)).unwrap();
    let store = open_store(repo.path()).unwrap();
    let stored = store.receipts(id).into_iter().find(|item| item.in_directory).unwrap();
    assert_eq!(store.receipt_folder(&stored), shared);
    assert_eq!(legacy_check_folder(&check_dir(repo.path(), id), id), Some(raw));
}

#[test]
fn public_folder_helpers_store_only() {
    let repo = TempDir::new().unwrap();
    let id = "cargo test";
    let (sealed, _, names) = receipt(RunScope::NoCheckFile, &current_platform(), 100, Verdict::Proven);
    let mut value = sealed.receipt;
    value.check.id = id.to_owned();
    let sealed = seal_receipt_built(value, "test-build");
    let mut store = open_store(repo.path()).unwrap();
    assert!(!publish_fixture(&mut store, &sealed, &names, RunScope::NoCheckFile, b"", &json!({})).unwrap().1.shared);
    let stored = store.receipts(id).into_iter().find(|item| !item.in_directory).unwrap();
    assert_eq!(store.receipt_folder(&stored), repo.path().join(".jin/receipts").join(check_folder_name(id)));
}
