use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{seal_receipt, LogPart, RunScope, Verdict};

use super::{open_store, PublishError, Published};

/// The `LogPart` of `b"abc"`.
fn abc_part() -> LogPart {
    LogPart { chars: 3, hash: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into() }
}

#[test]
fn publish_staged_moves_the_copy_in_when_the_receipt_names_it_and_keeps_nothing_when_not() {
    // Each row: case, the receipt's log part, whether it is kept.
    let rows = [
        ("the receipt names the copy", abc_part(), true),
        ("the receipt names other bytes", LogPart::default(), false),
    ];
    for (case, log, kept) in rows {
        let repo = TempDir::new().unwrap();
        let source = TempDir::new().unwrap();
        let log_path = source.path().join("run.log");
        fs::write(&log_path, b"abc").unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let staged = store.stage_log_path(&log_path).unwrap();
        let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
        let mut receipt = sealed.receipt;
        receipt.id = String::new();
        receipt.log = log;
        let sealed = seal_receipt(receipt);

        let published = store.publish_staged(&sealed, &names, RunScope::Whole, staged, &json!({}));

        let id = &sealed.receipt.id;
        let base = repo.path().join(".jin");
        assert_eq!(fs::read_dir(base.join("tmp")).unwrap().count(), 0, "{case}");
        if kept {
            assert_eq!(published, Ok(Published { shared: true, removed: Vec::new() }), "{case}");
            assert_eq!(fs::read(base.join(format!("logs/{id}.log"))).unwrap(), b"abc", "{case}");
            assert!(base.join(format!("receipts/unit/{id}.json")).exists(), "{case}");
            continue;
        }
        assert_eq!(published, Err(PublishError::LogChanged { path: log_path.clone() }), "{case}");
        for path in [
            format!("receipts/unit/{id}.json"),
            format!("receipts/unit/{id}.scope"),
            format!("logs/{id}.log"),
            format!("results/{id}.json"),
        ] {
            assert!(!base.join(&path).exists(), "{case}: unexpected {path}");
        }
        assert!(!repo.path().join("validation/jin").exists(), "{case}");
    }
}
