use std::{fs, time::Duration};

use receipts::{current_platform, open_store, seal_receipt_built, Published, RunScope, StagedRunOutput, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use super::answer_path_locks::while_folder_locked;

#[test]
fn publish_staged_locked_respects_folder_lock() {
    for parallel in [true, false] {
        let repo = TempDir::new().unwrap();
        let logs = TempDir::new().unwrap();
        let log = logs.path().join("run.log");
        fs::write(&log, b"known run log\n").unwrap();
        let store = open_store(repo.path()).unwrap();
        let staged = store.stage_log_path(&log).unwrap();
        let (plain, test_names) = test_receipt("unit", &current_platform(), 1, Verdict::Proven, &["t::a"]);
        let mut receipt = plain.receipt;
        receipt.log = staged.log.clone();
        let sealed = seal_receipt_built(receipt, "build-one");
        let id = sealed.receipt.id.clone();
        let text = sealed.text.clone();
        let output = StagedRunOutput { sealed, test_names, scope: RunScope::Whole, staged, results: json!([{"name": "t::a"}]) };
        let published = while_folder_locked(store, parallel, move |store, on_wait| {
            store.publish_staged_locked("unit", parallel, Duration::ZERO, on_wait, output).unwrap()
        });
        assert_eq!(published, Published { shared: true, removed: vec![] }, "parallel={parallel}");
        assert_eq!(fs::read_to_string(repo.path().join(format!("validation/jin/unit/{id}.json"))).unwrap(), text, "parallel={parallel}");
        assert_eq!(fs::read(repo.path().join(format!(".jin/logs/{id}.log"))).unwrap(), b"known run log\n", "parallel={parallel}");
    }
}
