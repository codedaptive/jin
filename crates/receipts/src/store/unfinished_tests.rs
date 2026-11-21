use std::fs;

use tempfile::TempDir;

use crate::key::ReceiptKey;

use super::{open_store, StartMark};

fn key() -> ReceiptKey {
    ReceiptKey { code: "c0de".into(), definition: "ab12".into() }
}

#[test]
fn this_processs_own_mark_is_not_unfinished() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    store.mark_start("unit", &key()).unwrap();
    assert!(!store.unfinished("unit", &key()));
}

#[test]
fn a_mark_whose_process_is_gone_is_unfinished_for_its_check_and_key_only() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    let dead = StartMark { check: "unit".into(), key: key(), pid: i32::MAX as u32, started_ms: 1 };
    fs::write(repo.path().join(".tensile/marks/dead.json"), serde_json::to_vec(&dead).unwrap()).unwrap();
    assert!(store.unfinished("unit", &key()));
    assert!(!store.unfinished("lint", &key()));
    assert!(!store.unfinished("unit", &ReceiptKey { code: "beef".into(), definition: "ab12".into() }));
}
