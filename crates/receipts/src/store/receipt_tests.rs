use std::collections::BTreeMap;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{seal_receipt, RunScope, Verdict};

use super::{open_store, publish_fixture};

#[test]
fn a_receipt_comes_back_by_id_from_the_directory_first_then_the_store() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (whole, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (whole, _) = publish_fixture(&mut store, &whole, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (failed, names) = test_receipt("lint", "linux-x86_64", 2, Verdict::Failed, &["l"]);
    let (failed, _) = publish_fixture(&mut store, &failed, &names, RunScope::Failed, b"", &json!({})).unwrap();
    let store_copy = repo.path().join(".jin/receipts/unit").join(format!("{}.json", whole.receipt.id));
    assert!(store_copy.exists(), "the store keeps its own copy of the directory receipt");

    let rows = [
        ("in the directory and the store", whole.receipt.id.as_str(), Some((whole.receipt.id.as_str(), true))),
        ("in the store only", failed.receipt.id.as_str(), Some((failed.receipt.id.as_str(), false))),
        ("well formed, unknown", "0123456789abcdef", None),
        ("empty", "", None),
        ("uppercase", "ABCDEF0123456789", None),
        ("escapes", "../escape", None),
    ];
    for (case, id, expected) in rows {
        let found = store.receipt(id);
        let seen = found.as_ref().map(|stored| (stored.receipt.id.as_str(), stored.in_directory));
        assert_eq!(seen, expected, "{case}");
    }
    assert_eq!(store.receipt(&failed.receipt.id).unwrap().scope, RunScope::Failed);
}

#[test]
fn a_receipt_published_with_files_comes_back_by_id_without_them() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (plain, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let mut receipt = plain.receipt;
    receipt.code.files = BTreeMap::from([("src/a.rs".to_owned(), "d1".to_owned())]);
    let sealed = seal_receipt(receipt);
    let (sealed, _) = publish_fixture(&mut store, &sealed, &names, RunScope::Failed, b"", &json!({})).unwrap();
    let mut expected = sealed.receipt.clone();
    expected.code.files = BTreeMap::new();

    for (case, store) in [("as published", store), ("reopened", open_store(repo.path()).unwrap())] {
        assert_eq!(store.receipt(&sealed.receipt.id).map(|stored| stored.receipt), Some(expected.clone()), "{case}");
    }
}
