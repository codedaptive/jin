use std::fs;
use std::path::Path;
use std::process;

use tempfile::TempDir;

use crate::key::ReceiptKey;

use super::{dead_marks, StartMark};

/// A pid no process has: the largest a pid can be.
const DEAD_PID: u32 = i32::MAX as u32;

fn key(code: &str) -> ReceiptKey {
    ReceiptKey { code: code.into(), definition: "ab12".into() }
}

fn put(base: &Path, name: &str, check: &str, key: ReceiptKey, pid: u32) -> std::path::PathBuf {
    let path = base.join("marks").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, serde_json::to_vec(&StartMark { check: check.into(), key, pid, started_ms: 1 }).unwrap()).unwrap();
    path
}

#[test]
fn only_a_dead_mark_of_this_check_and_key_is_listed() {
    let base = TempDir::new().unwrap();
    let dead = put(base.path(), "a.json", "unit", key("c0de"), DEAD_PID);
    put(base.path(), "b.json", "unit", key("c0de"), process::id());
    put(base.path(), "c.json", "unit", key("beef"), DEAD_PID);
    put(base.path(), "d.json", "lint", key("c0de"), DEAD_PID);
    fs::write(base.path().join("marks/e.json"), "torn").unwrap();
    assert_eq!(dead_marks(base.path(), "unit", &key("c0de")), vec![dead]);
}

#[test]
fn no_marks_folder_lists_nothing() {
    let base = TempDir::new().unwrap();
    assert!(dead_marks(base.path(), "unit", &key("c0de")).is_empty());
}
