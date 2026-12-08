use std::fs;

use receipts::{answer_on_platform, check_dir, current_platform, key_of, open_store, CheckRules, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;
use crate::support::receipt;

#[test]
fn store_rebuilds_and_notices_directory_changes() {
    let repo = TempDir::new().unwrap();
    let (first, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let key = key_of(&first.receipt);
    let mut store = open_store(repo.path()).unwrap();
    let (first, published) = publish_fixture(&mut store, &first, &names, scope, b"log", &json!({})).unwrap();
    assert!(published.shared);
    assert_eq!(answer_on_platform(&store.receipts("unit"), &key, &CheckRules::default(), &current_platform()).answer.unwrap().receipt.id, first.receipt.id);
    let log = repo.path().join(".jin/logs").join(format!("{}.log", first.receipt.id));
    assert_eq!(fs::read(&log).unwrap(), b"log");
    drop(store);

    fs::remove_dir_all(repo.path().join(".jin")).unwrap();
    let store = open_store(repo.path()).unwrap();
    let rebuilt = store.receipts("unit");
    assert_eq!(rebuilt.len(), 1);
    assert!(rebuilt[0].in_directory);
    assert_eq!(answer_on_platform(&rebuilt, &key, &CheckRules::default(), &current_platform()).answer.unwrap().receipt.id, first.receipt.id);
    assert!(!log.exists());
    drop(store);

    let other = TempDir::new().unwrap();
    let (second, scope, names) = receipt(RunScope::Whole, "macos-arm64", 200, Verdict::Proven);
    let mut other_store = open_store(other.path()).unwrap();
    let (second, _) = publish_fixture(&mut other_store, &second, &names, scope, b"", &json!({})).unwrap();
    let filename = format!("{}.json", second.receipt.id);
    fs::copy(check_dir(other.path(), "unit").join(&filename), check_dir(repo.path(), "unit").join(&filename)).unwrap();
    fs::remove_file(check_dir(repo.path(), "unit").join(format!("{}.json", first.receipt.id))).unwrap();

    let store = open_store(repo.path()).unwrap();
    let receipts = store.receipts("unit");
    assert!(receipts.iter().any(|r| r.receipt.id == second.receipt.id && r.in_directory));
    assert!(!receipts.iter().any(|r| r.receipt.id == first.receipt.id && r.in_directory));
    assert_eq!(answer_on_platform(&receipts, &key, &CheckRules::default(), &current_platform()).answer.unwrap().receipt.id, second.receipt.id);
}
