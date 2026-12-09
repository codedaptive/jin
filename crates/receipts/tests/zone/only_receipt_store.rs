use std::fs;

use receipts::{check_dir, open_store, seal_receipt, Published, Receipt, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;
use crate::support::receipt;

#[test]
fn an_only_receipt_is_kept_in_the_store_only_with_scope_only_whatever_scope_is_passed() {
    for scope in [RunScope::Whole, RunScope::Reach, RunScope::Failed] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (earlier, _, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
        let (earlier, _) = publish_fixture(&mut store, &earlier, &names, RunScope::Whole, b"", &json!({})).unwrap();
        let (plain, _, names) = receipt(RunScope::Whole, "linux-x86_64", 200, Verdict::Proven);
        let only =
            seal_receipt(Receipt { selection: "only".into(), only: Some(vec!["suite::one".into()]), ..plain.receipt });

        let (only, published) = publish_fixture(&mut store, &only, &names, scope, b"", &json!({})).unwrap();
        let id = only.receipt.id.clone();

        assert_eq!(published, Published { shared: false, removed: Vec::new() }, "{scope:?}");
        let base = repo.path().join(".jin");
        assert_eq!(fs::read_to_string(base.join(format!("receipts/unit/{id}.scope"))).unwrap(), "\"only\"", "{scope:?}");
        assert!(!repo.path().join(format!("validation/jin/unit/{id}.json")).exists(), "{scope:?}");
        assert!(repo.path().join(format!("validation/jin/unit/{}.json", earlier.receipt.id)).exists(), "{scope:?}");
        let stored = store.receipt(&id).unwrap();
        assert_eq!((stored.scope, stored.in_directory), (RunScope::Only, false), "{scope:?}");
    }
}

#[test]
fn an_only_receipt_placed_in_the_directory_is_indexed_as_only() {
    let repo = TempDir::new().unwrap();
    let (plain, _, _) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let only = seal_receipt(Receipt { selection: "only".into(), only: Some(vec!["suite::one".into()]), ..plain.receipt });
    let folder = check_dir(repo.path(), "unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", only.receipt.id)), &only.text).unwrap();

    let store = open_store(repo.path()).unwrap();
    let seen: Vec<_> =
        store.receipts("unit").into_iter().map(|stored| (stored.receipt.id, stored.scope, stored.in_directory)).collect();
    assert_eq!(seen, vec![(only.receipt.id.clone(), RunScope::Only, true)]);
}
