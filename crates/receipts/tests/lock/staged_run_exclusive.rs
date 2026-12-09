use std::fs;
use std::time::Duration;

use receipts::{log_part_from_path, open_store, seal_receipt_built, Narrowing, ReceiptKey, RunScope, Store, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use super::{run_locked_staged, RunAnswer, StagedRunOutput};

#[test]
fn staged_run_publishes_receipt_and_log() {
    let repo = TempDir::new().unwrap();
    let logs = TempDir::new().unwrap();
    let log_file = logs.path().join("run.log");
    let bytes = b"known run log\n";
    fs::write(&log_file, bytes).unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let key = ReceiptKey { code: "c0de".into(), definition: "ab12".into() };
    let mut staged_path = None;
    let mut receipt_id = None;

    let answer = run_locked_staged(
        &mut store, "unit", &key, &Narrowing::default(), false, Duration::from_millis(2),
        &mut |_| panic!("no one holds the lock"),
        |store: &Store| {
            let staged = store.stage_log_path(&log_file).unwrap();
            assert!(staged.path().is_file());
            assert!(staged.path().starts_with(repo.path().join(".jin/tmp")));
            staged_path = Some(staged.path().to_path_buf());
            let (sealed, test_names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
            let mut receipt = sealed.receipt;
            receipt.log = staged.log.clone();
            let sealed = seal_receipt_built(receipt, "fixture-build");
            receipt_id = Some(sealed.receipt.id.clone());
            Ok(StagedRunOutput { sealed, test_names, scope: RunScope::Whole, staged, results: json!({}) })
        },
    ).unwrap();

    let id = receipt_id.unwrap();
    assert!(matches!(answer, RunAnswer::Ran { receipt, .. } if receipt.id == id));
    let stored = store.receipts("unit");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].receipt.id, id);
    let published_log = repo.path().join(format!(".jin/logs/{id}.log"));
    assert!(published_log.is_file());
    assert_eq!(fs::read(&published_log).unwrap(), bytes);
    assert_eq!(stored[0].receipt.log, log_part_from_path(&published_log).unwrap());
    assert!(!staged_path.unwrap().exists());
    assert_eq!(fs::read_dir(repo.path().join(".jin/marks")).map(|entries| entries.count()).unwrap_or(0), 0);
}
