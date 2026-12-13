//! The same operations on a fresh database and a shared memory store.
use ccsrv_db::OpenMode;
use cjin_rows::Row;
use cjin_store::*;
use cjin_store_db::open_store;
use store_memory::Memory;

pub(super) fn both(check: impl Fn(&dyn Store)) {
    check(&Memory::default());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("proof");
    check(&open_store(path.to_str().unwrap(), OpenMode::Write).unwrap());
}
pub(super) fn run<'a>(key: &'a str, outcome: &'a str, rows: &'a [Row]) -> SavedRun<'a> {
    SavedRun { test: "a", key, rows, duration_ms: 42, platform: "p", outcome, output: "log", caller: "test", group: None }
}
