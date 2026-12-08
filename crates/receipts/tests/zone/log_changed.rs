use std::fs::{self, OpenOptions};
use std::io::Write;

use receipts::{log_part_from_path, open_store, seal_receipt, LogPart, PublishError, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::support::receipt;

#[test]
fn log_changed_staged_copy_is_kept_even_when_source_grows() {
    let repo = TempDir::new().unwrap();
    let source = TempDir::new().unwrap();
    let log_path = source.path().join("run.log");
    fs::write(&log_path, b"line one\n").unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let staged = store.stage_log_path(&log_path).unwrap();
    let staged_log = staged.log.clone();
    OpenOptions::new().append(true).open(&log_path).unwrap().write_all(b"line two\n").unwrap();

    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut r = sealed.receipt.clone();
    r.id = String::new();
    r.log = staged_log.clone();
    let sealed = seal_receipt(r);
    store.publish_staged(&sealed, &names, scope, staged, &json!({})).unwrap();

    let kept = repo.path().join(format!(".jin/logs/{}.log", sealed.receipt.id));
    assert_eq!(fs::read(&kept).unwrap(), b"line one\n");
    assert_eq!(staged_log, log_part_from_path(&kept).unwrap());
    assert_eq!(staged_log, LogPart {
        chars: 9,
        hash: "31f21b1dae81d3f32f40e38134bc688e6f7df4f08dde1d7d2cda3c4b59104e1c".into(),
    });
}

#[test]
fn log_changed_after_sealing_keeps_nothing() {
    let repo = TempDir::new().unwrap();
    let source = TempDir::new().unwrap();
    let log_path = source.path().join("run.log");
    fs::write(&log_path, b"line one\n").unwrap();
    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut r = sealed.receipt.clone();
    r.id = String::new();
    r.log = log_part_from_path(&log_path).unwrap();
    let sealed = seal_receipt(r);
    OpenOptions::new().append(true).open(&log_path).unwrap().write_all(b"line two\n").unwrap();

    let mut store = open_store(repo.path()).unwrap();
    let staged = store.stage_log_path(&log_path).unwrap();
    let error = store.publish_staged(&sealed, &names, scope, staged, &json!({})).unwrap_err();
    assert_eq!(error, PublishError::LogChanged { path: log_path.to_path_buf() });
    let id = &sealed.receipt.id;
    let base = repo.path().join(".jin");
    for path in [
        format!("receipts/unit/{id}.json"),
        format!("receipts/unit/{id}.scope"),
        format!("logs/{id}.log"),
        format!("results/{id}.json"),
    ] {
        assert!(!base.join(&path).exists(), "unexpected {path}");
    }
    assert_eq!(fs::read_dir(base.join("tmp")).unwrap().count(), 0);
    assert!(!repo.path().join("validation/jin").exists());
}
