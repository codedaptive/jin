use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};

use super::open_store;

#[test]
fn only_the_named_checks_receipts_come_back_with_where_each_is() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (whole, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    store.publish(&whole, &names, RunScope::Whole, b"", &json!({})).unwrap();
    let (partial, names) = test_receipt("unit", "linux-x86_64", 2, Verdict::Failed, &["a"]);
    store.publish(&partial, &names, RunScope::Failed, b"", &json!({})).unwrap();
    let (lint, names) = test_receipt("lint", "linux-x86_64", 3, Verdict::Proven, &["l"]);
    store.publish(&lint, &names, RunScope::Whole, b"", &json!({})).unwrap();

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
