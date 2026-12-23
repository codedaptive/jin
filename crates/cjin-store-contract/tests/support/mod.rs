// codechi:test zit
//! The same operations on a fresh database and a shared memory store.
use ccsrv_db::OpenMode;
use cjin_rows::Row;
use cjin_store::*;
use cjin_store_db::{open_store, store_path};
use rusqlite::{params, Connection};
use store_memory::{Damage, Memory};

#[allow(dead_code)]
pub(super) const VERSION: i64 = 13;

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

#[allow(dead_code)]
pub(super) fn to_older(dir: &std::path::Path, version: i64, case: &str, statements: &[&str]) {
    let sql = Connection::open(store_path(dir, "proof")).unwrap();
    let count: i64 = sql.query_row("SELECT count(*) FROM input_blocks", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0, "version {version}, {case}");
    sql.execute_batch(&format!("\
        INSERT INTO input_blocks(id, data) SELECT 0, json_group_array(json_array(kind, name, hash)) \
        FROM (SELECT kind, name, hash FROM input_rows ORDER BY position); \
        DROP TABLE input_members; DROP TABLE input_rows; \
        UPDATE _storagekit_migrations SET version={version} WHERE kit_id='ccjin';"
    )).unwrap();
    for statement in statements {
        assert!(sql.execute(statement, []).unwrap() > 0, "version {version}, {case}: {statement}");
    }
    let actual_version: i64 = sql.query_row(
        "SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)
    ).unwrap();
    assert_eq!(actual_version, version, "version {version}, {case}");
}
