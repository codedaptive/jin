use std::fs;

use receipts::{
    answer_on_platform, check_dir, current_platform, key_of, open_store, read_receipt_file, CheckRules,
    ReceiptFileError, RunScope, Verdict,
};
use serde_json::{json, Value};
use tempfile::TempDir;

use crate::store::publish_fixture;
use crate::support::receipt;

#[test]
fn mismatched_receipts_are_refused_and_partial_or_unavailable_stay_local() {
    let repo = TempDir::new().unwrap();
    let (valid, _, _) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let key = key_of(&valid.receipt);
    let directory = check_dir(repo.path(), "unit");
    fs::create_dir_all(&directory).unwrap();
    let valid_path = directory.join(format!("{}.json", valid.receipt.id));
    fs::write(&valid_path, &valid.text).unwrap();
    assert_eq!(read_receipt_file(&valid_path).unwrap().id, valid.receipt.id);
    let wrong_name = directory.join("wrong-id.json");
    fs::copy(&valid_path, &wrong_name).unwrap();
    let mut edited: Value = serde_json::from_str(&valid.text).unwrap();
    edited["outcome"]["reason"] = json!("edited after sealing");
    fs::write(&valid_path, serde_json::to_vec(&edited).unwrap()).unwrap();

    for path in [&wrong_name, &valid_path] {
        match read_receipt_file(path) {
            Err(ReceiptFileError::NameMismatch { path: refused, .. }) => assert_eq!(&refused, path),
            other => panic!("expected NameMismatch for {}: {other:?}", path.display()),
        }
    }
    let mut store = open_store(repo.path()).unwrap();
    let refused = store.refused().join("\n");
    assert!(refused.contains("wrong-id.json"));
    assert!(refused.contains(&format!("{}.json", valid.receipt.id)));
    assert!(answer_on_platform(&store.receipts("unit"), &key, &CheckRules::default(), &current_platform()).answer.is_none());

    let (partial, scope, names) = receipt(RunScope::Failed, "linux-x86_64", 200, Verdict::Proven);
    let (partial, published) = publish_fixture(&mut store, &partial, &names, scope, b"", &json!({})).unwrap();
    assert!(!published.shared);
    let (unavailable, scope, names) = receipt(RunScope::Whole, "macos-arm64", 300, Verdict::NotAvailable);
    let (unavailable, published) = publish_fixture(&mut store, &unavailable, &names, scope, b"", &json!({})).unwrap();
    assert!(!published.shared);
    let stored = store.receipts("unit");
    for id in [&partial.receipt.id, &unavailable.receipt.id] {
        assert!(stored.iter().any(|r| &r.receipt.id == id && !r.in_directory));
        assert!(!directory.join(format!("{id}.json")).exists());
        assert!(repo.path().join(".jin/receipts/unit").join(format!("{id}.json")).exists());
    }
    assert!(answer_on_platform(&stored, &key, &CheckRules::default(), &current_platform()).answer.is_none());
    assert!(wrong_name.exists());
    assert!(valid_path.exists());
}
