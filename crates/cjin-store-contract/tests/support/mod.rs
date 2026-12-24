// codechi:test zit
//! The same operations on a fresh database and a shared memory store.
use ccsrv_db::OpenMode;
use cjin_rows::Row;
use cjin_store::*;
use cjin_store_db::{open_store, store_path};
use rusqlite::{params, Connection};
use store_memory::{Damage, Memory};

#[allow(dead_code)]
pub(super) const VERSION: i64 = 14;

#[allow(dead_code)]
pub(super) fn both(check: impl Fn(&dyn Store)) {
    check(&Memory::default());
    let dir = tempfile::tempdir().unwrap();
    check(&open_store(dir.path(), "proof", OpenMode::Write).unwrap());
}
#[allow(dead_code)]
pub(super) fn damaged(case: &str, seed: impl Fn(&dyn Store), damage: &[Damage], check: impl Fn(&dyn Store)) {
    let memory = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let store = Memory::default();
        seed(&store);
        for item in damage {
            assert!(store.lose(item.clone()).unwrap(), "{case}: memory {item:?}");
        }
        check(&store);
    }));
    let database = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
        seed(&store);
        drop(store);
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for item in damage {
            let (statement, test, key) = match item {
                Damage::SetGone { test, key } => ("DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key=?2)", test, key),
                Damage::RowGone { test, key } => ("DELETE FROM input_rows WHERE position IN (SELECT position FROM input_members WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key=?2))", test, key),
            };
            assert!(sql.execute(statement, params![test, key]).unwrap() > 0, "{case}: database {item:?}");
        }
        drop(sql);
        check(&open_store(dir.path(), "proof", OpenMode::ReadOnly).unwrap());
    }));
    assert!(memory.is_ok() && database.is_ok(), "{case}: memory {}, database {}", if memory.is_ok() { "pass" } else { "FAIL" }, if database.is_ok() { "pass" } else { "FAIL" });
}
#[allow(dead_code)]
pub(super) fn prune() -> Prune {
    Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }
}
pub(super) fn run<'a>(key: &'a str, outcome: &'a str, rows: &'a [Row]) -> SavedRun<'a> {
    SavedRun { test: "a", key, rows, duration_ms: 42, platform: "p", outcome, output: "log", caller: "test", group: None }
}
