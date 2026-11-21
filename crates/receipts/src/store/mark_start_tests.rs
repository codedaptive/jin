use std::fs;
use std::process;

use tempfile::TempDir;

use crate::key::ReceiptKey;

use super::{open_store, StartMark};

fn key() -> ReceiptKey {
    ReceiptKey { code: "c0de".into(), definition: "ab12".into() }
}

#[test]
fn a_mark_names_the_check_key_and_this_process_under_marks() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    let path = store.mark_start("unit", &key()).unwrap();
    assert_eq!(path.parent().unwrap(), repo.path().join(".tensile/marks"));
    let mark: StartMark = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!((mark.check.as_str(), &mark.key, mark.pid), ("unit", &key(), process::id()));
    assert!(mark.started_ms > 0);
}

#[test]
fn two_marks_of_one_process_are_two_files() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    let first = store.mark_start("unit", &key()).unwrap();
    let second = store.mark_start("unit", &key()).unwrap();
    assert_ne!(first, second);
    assert!(first.exists() && second.exists());
}
