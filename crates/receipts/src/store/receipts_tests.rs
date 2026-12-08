use std::collections::BTreeMap;
use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{seal_full_receipt_built, seal_receipt, FullReceipt, RunScope, SealedReceipt, Verdict};

use super::{open_store, publish_fixture};

#[test]
fn only_the_named_checks_receipts_come_back_with_where_each_is() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (whole, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (whole, _) = publish_fixture(&mut store, &whole, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (partial, names) = test_receipt("unit", "linux-x86_64", 2, Verdict::Failed, &["a"]);
    let (partial, _) = publish_fixture(&mut store, &partial, &names, RunScope::Failed, b"", &json!({})).unwrap();
    let (lint, names) = test_receipt("lint", "linux-x86_64", 3, Verdict::Proven, &["l"]);
    publish_fixture(&mut store, &lint, &names, RunScope::Whole, b"", &json!({})).unwrap();

    let mut seen: Vec<_> = store
        .receipts("unit")
        .into_iter()
        .map(|stored| (stored.receipt.id, stored.scope, stored.in_directory))
        .collect();
    seen.sort_by_key(|(_, _, in_directory)| !*in_directory);
    assert_eq!(
        seen,
        vec![(whole.receipt.id.clone(), RunScope::Whole, true), (partial.receipt.id.clone(), RunScope::Failed, false)]
    );
    assert!(store.receipts("absent").is_empty());
}

/// Receipt `n` of check `unit` from `test_receipt`, sealed again carrying the covered file `path`.
fn with_file(n: u64, path: &str) -> (SealedReceipt, Vec<String>) {
    let (plain, names) = test_receipt("unit", "linux-x86_64", n, Verdict::Proven, &["a"]);
    let mut receipt = plain.receipt;
    receipt.code.files = BTreeMap::from([(path.to_owned(), "d1".to_owned())]);
    (seal_receipt(receipt), names)
}

#[test]
fn a_receipt_published_with_files_comes_back_without_them() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (whole, names) = with_file(1, "src/a.rs");
    let (whole, _) = publish_fixture(&mut store, &whole, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (local, names) = with_file(2, "src/b.rs");
    let (local, _) = publish_fixture(&mut store, &local, &names, RunScope::Failed, b"", &json!({})).unwrap();

    for (case, store) in [("as published", store), ("reopened", open_store(repo.path()).unwrap())] {
        let mut seen: Vec<_> = store
            .receipts("unit")
            .into_iter()
            .map(|stored| (stored.receipt.id, stored.receipt.code.files.len(), stored.in_directory))
            .collect();
        seen.sort_by_key(|(_, _, in_directory)| !*in_directory);
        assert_eq!(seen, vec![(whole.receipt.id.clone(), 0, true), (local.receipt.id.clone(), 0, false)], "{case}");
    }
}

#[test]
fn a_receipt_a_newer_one_names_in_replaces_is_left_out_but_still_read_by_id() {
    let repo = TempDir::new().unwrap();
    let (old, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (plain, _) = test_receipt("unit", "linux-x86_64", 2, Verdict::Failed, &["a"]);
    let new = seal_full_receipt_built(FullReceipt {
        receipt: plain.receipt, numbers: vec![], reproduces: None, replaces: vec![old.receipt.id.clone()], settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    }, "build-one")
    .unwrap();
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    for sealed in [&old, &new] {
        fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    }
    let store = open_store(repo.path()).unwrap();
    let ids: Vec<_> = store.receipts("unit").into_iter().map(|stored| stored.receipt.id).collect();
    assert_eq!(ids, vec![new.receipt.id.clone()]);
    assert_eq!(store.receipt(&old.receipt.id).map(|stored| stored.receipt.id), Some(old.receipt.id.clone()));
}
