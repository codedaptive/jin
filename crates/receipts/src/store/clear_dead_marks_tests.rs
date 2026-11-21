use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::key::ReceiptKey;

use super::{open_store, StartMark};

fn key(code: &str) -> ReceiptKey {
    ReceiptKey { code: code.into(), definition: "ab12".into() }
}

fn put_dead(repo: &TempDir, name: &str, key: ReceiptKey) -> PathBuf {
    let path = repo.path().join(".tensile/marks").join(name);
    let mark = StartMark { check: "unit".into(), key, pid: i32::MAX as u32, started_ms: 1 };
    fs::write(&path, serde_json::to_vec(&mark).unwrap()).unwrap();
    path
}

#[test]
fn dead_marks_of_the_key_go_and_live_or_other_marks_stay() {
    let repo = TempDir::new().unwrap();
    let store = open_store(repo.path()).unwrap();
    let dead = put_dead(&repo, "dead.json", key("c0de"));
    let other = put_dead(&repo, "other.json", key("beef"));
    let live = store.mark_start("unit", &key("c0de")).unwrap();
    store.clear_dead_marks("unit", &key("c0de")).unwrap();
    assert!(!dead.exists());
    assert!(other.exists());
    assert!(live.exists());
    assert!(!store.unfinished("unit", &key("c0de")));
}
