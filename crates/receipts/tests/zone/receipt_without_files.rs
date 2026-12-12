use std::collections::BTreeMap;
use std::fs;

use receipts::{check_dir, current_platform, open_store, seal_receipt, RunScope, Verdict};
use serde_json::{json, Value};
use tempfile::TempDir;

use crate::support::receipt;

#[test]
fn published_receipt_omits_files_but_keeps_digests() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, _, names) = receipt(RunScope::Whole, &current_platform(), 100, Verdict::Proven);
    let files = BTreeMap::from([
        ("src/main.txt".to_owned(), "digest-one".to_owned()),
        ("src/lib.txt".to_owned(), "digest-two".to_owned()),
    ]);
    let log = repo.path().join("run.log");
    fs::write(&log, b"").unwrap();
    let staged = store.stage_log_path(&log).unwrap();
    let mut receipt = sealed.receipt;
    receipt.log = staged.log.clone();
    receipt.code.files = files.clone();
    let sealed = seal_receipt(receipt);
    let published = store.publish_staged(&sealed, &names, RunScope::Whole, staged, &json!({})).unwrap();
    assert!(published.shared);

    let id = &sealed.receipt.id;
    let shared = check_dir(repo.path(), "unit").join(format!("{id}.json"));
    let kept = repo.path().join(".jin/receipts").join(shared.parent().unwrap().file_name().unwrap()).join(format!("{id}.json"));
    for path in [kept, shared] {
        let value: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert!(value["code"].get("files").is_none());
    }
    let digests: BTreeMap<String, String> = serde_json::from_slice(
        &fs::read(repo.path().join(".jin/digests").join(format!("{id}.json"))).unwrap(),
    ).unwrap();
    assert_eq!(digests, files);
}
