// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_rows::Row;
use cjin_store::*;
use cjin_store_db::{open_store, store_path};
use rusqlite::{params, Connection};
use store_memory::{Damage, Memory};

#[allow(dead_code)]
pub(super) const VERSION: i64 = 22;

#[allow(dead_code)]
pub(super) fn mark_version(sql: &Connection, version: i64) {
    sql.execute("UPDATE _storagekit_migrations SET version=?1 WHERE kit_id='ccjin'", [version]).unwrap();
    if version < 22 {
        sql.execute_batch("DROP TABLE file_times;
            ALTER TABLE observations DROP COLUMN duration_ms;
            ALTER TABLE registrations RENAME TO measured;
            CREATE TABLE registrations (test TEXT NOT NULL, key TEXT NOT NULL, duration_ms INTEGER NOT NULL,
                platform TEXT NOT NULL, time INTEGER NOT NULL, PRIMARY KEY (test, key));
            INSERT INTO registrations SELECT test, key, duration_ms, platform, time FROM measured;
            DROP TABLE measured;").unwrap();
    }
    if version < 21 {
        for table in ["observations", "outputs", "holds"] {
            sql.execute_batch(&format!("DROP INDEX IF EXISTS {table}_serial; ALTER TABLE {table} DROP COLUMN serial;")).unwrap();
        }
    }
    if version <= 10 { sql.execute_batch("DROP TABLE IF EXISTS env_digest_pending;").unwrap(); }
}

#[allow(dead_code)]
pub(super) fn read(observed: &[Recorded]) -> Vec<&Observation> {
    observed.iter().map(|record| match record {
        Recorded::Read(row) => row,
        Recorded::Damaged(row) => panic!("missing observation: {row:?}"),
    }).collect()
}
#[allow(dead_code)]
pub(super) fn both(check: impl Fn(&dyn Store)) {
    check(&Memory::default());
    let dir = tempfile::tempdir().unwrap();
    check(&open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
}
#[allow(dead_code)]
pub(super) fn both_kinds(check: impl Fn(&dyn Store, &dyn Store)) {
    let kinds: RunnerKinds = [("sw".into(), "swift".into()), ("rs".into(), "cargo".into())].into();
    let memory = Memory::default();
    check(&memory, &memory.clone().with_kinds(kinds.clone()));
    let dir = tempfile::tempdir().unwrap();
    let plain = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let configured = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_kinds(kinds);
    check(&plain, &configured);
}

#[allow(dead_code)]
pub(super) fn start(pid: u32, started_ms: i64, folder: &str) -> CallStart {
    CallStart { pid, started_ms, folder: folder.into(), commit: None, kind: CallKind::Prove }
}

#[allow(dead_code)]
pub(super) fn both_handles_inspected(check: impl Fn(&dyn Fn() -> Box<dyn Store>, &dyn Fn(), Option<&Connection>)) {
    let memory = Memory::default();
    check(&|| Box::new(memory.reopen()), &|| memory.pass_time(std::time::Duration::from_secs(3601)), None);
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    check(&|| Box::new(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap()), &|| {
        sql.execute("UPDATE holds SET id='2000-01-01T00:00:00Z' WHERE holder='call' AND what='written'", []).unwrap();
    }, Some(&sql));
}

#[allow(dead_code)]
pub(super) fn assert_observation_rows(sql: Option<&Connection>, id: &str, expected: i64) {
    if let Some(sql) = sql {
        let count = sql.query_row::<i64, _, _>("SELECT count(*) FROM observations WHERE id=?1", [id], |row| row.get(0)).unwrap();
        assert_eq!(count, expected, "observation {id}");
    }
}

#[allow(dead_code)]
pub(super) fn both_handles_timed(check: impl Fn(&dyn Fn() -> Box<dyn Store>, &dyn Fn(std::time::Duration))) {
    let memory = Memory::default();
    check(&|| Box::new(memory.reopen()), &|by| memory.pass_time(by));
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    check(&|| Box::new(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap()), &|by| {
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let shift = format!("-{} seconds", by.as_secs());
        assert_eq!(sql.execute("UPDATE holds SET id=strftime('%Y-%m-%dT%H:%M:%SZ', id, ?1) WHERE holder='call' AND what='written'", [&shift]).unwrap(), 1);
        assert_eq!(sql.execute("UPDATE calls SET last_write=strftime('%Y-%m-%dT%H:%M:%SZ', last_write, ?1)", [&shift]).unwrap(), 1);
    });
}

#[allow(dead_code)]
pub(super) fn both_latched_handles(limit: std::time::Duration, check: impl Fn(&dyn Store, &dyn Store, Deadline)) {
    let memory = Memory::default();
    let deadline = Deadline::new(limit);
    check(&memory.reopen().with_deadline(deadline.clone()), &memory.reopen(), deadline);
    let dir = tempfile::tempdir().unwrap();
    let deadline = Deadline::new(limit);
    let stopped = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_deadline(deadline.clone());
    let other = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    check(&stopped, &other, deadline);
}

#[allow(dead_code)]
pub(super) fn damaged(case: &str, mode: OpenMode, seed: impl Fn(&dyn Store), damage: &[Damage], check: impl Fn(&dyn Store)) {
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
        let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        seed(&store);
        drop(store);
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for item in damage {
            let changed = match item {
                Damage::SetGone { test, key } => sql.execute("DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key=?2)", params![test, key]),
                Damage::RowGone { test, key } => sql.execute("DELETE FROM input_rows WHERE position IN (SELECT position FROM input_members WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key=?2))", params![test, key]),
                Damage::Unreadable { id, .. } => sql.execute("UPDATE observations SET reason=X'00' WHERE id=?1", [id]),
                Damage::IdUnreadable { id } => sql.execute("UPDATE observations SET id=CAST(id AS BLOB) WHERE id=?1", [id]),
            }.unwrap();
            assert!(changed > 0, "{case}: database {item:?}");
        }
        drop(sql);
        check(&open_store(dir.path(), "proof", "proof", mode).unwrap());
    }));
    assert!(memory.is_ok() && database.is_ok(), "{case}: memory {}, database {}", if memory.is_ok() { "pass" } else { "FAIL" }, if database.is_ok() { "pass" } else { "FAIL" });
}
#[allow(dead_code)]
pub(super) fn both_with_damage(check: impl Fn(&dyn Store, &dyn Fn(&str), &dyn Fn())) {
    let memory = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let memory = Memory::default();
        check(&memory, &|id| {
            assert!(memory.lose(Damage::Unreadable { id: id.into(), reason: "its reason is not text".into() }).unwrap());
        }, &|| memory.pass_time(std::time::Duration::from_secs(1)));
    }));
    let database = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let dir = tempfile::tempdir().unwrap();
        let database = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        check(&database, &|id| {
            assert_eq!(sql.execute("UPDATE observations SET reason=X'00' WHERE id=?1", [id]).unwrap(), 1);
        }, &|| {
            sql.execute("UPDATE observations SET time=time-1000", []).unwrap();
            sql.execute("UPDATE registrations SET time=time-1000", []).unwrap();
        });
    }));
    assert!(memory.is_ok() && database.is_ok(), "memory {}, database {}", if memory.is_ok() { "pass" } else { "FAIL" }, if database.is_ok() { "pass" } else { "FAIL" });
}

#[allow(dead_code)]
pub(super) fn both_with_id_damage(check: impl Fn(&dyn Store, &dyn Fn(&str), &dyn Fn(), Option<&Connection>)) {
    let memory = Memory::default();
    check(&memory, &|id| {
        assert!(memory.lose(Damage::IdUnreadable { id: id.into() }).unwrap());
    }, &|| memory.pass_time(std::time::Duration::from_secs(1)), None);
    let dir = tempfile::tempdir().unwrap();
    let database = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    check(&database, &|id| {
        assert_eq!(sql.execute("UPDATE observations SET id=CAST(id AS BLOB) WHERE id=?1", [id]).unwrap(), 1);
    }, &|| {
        sql.execute("UPDATE observations SET time=time-1000", []).unwrap();
        sql.execute("UPDATE registrations SET time=time-1000", []).unwrap();
    }, Some(&sql));
}

#[allow(dead_code)]
pub(super) fn both_built(build: Option<&str>, check: impl Fn(&dyn Store)) {
    check(&Memory::default().with_build(build.map(str::to_string)));
    let dir = tempfile::tempdir().unwrap();
    check(&open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_build(build.map(str::to_string)));
}
#[allow(dead_code)]
pub(super) fn prune() -> Prune {
    Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }
}
#[allow(dead_code)]
pub(super) fn run<'a>(key: &'a str, outcome: &'a str, rows: &'a [Row]) -> SavedRun<'a> {
    SavedRun { test: "a", key, rows, duration_ms: Some(42), platform: "p", outcome, reason: None, output: "log", caller: "test", group: None }
}
#[allow(dead_code)]
pub(super) fn assert_no_unlinked_sets(dir: &std::path::Path) {
    let sql = Connection::open(store_path(dir, "proof")).unwrap();
    let count = |query| sql.query_row::<i64, _, _>(query, [], |row| row.get(0)).unwrap();
    assert!(count("SELECT count(*) FROM input_sets") > 0);
    assert_eq!(count("SELECT count(*) FROM input_sets WHERE digest NOT IN (SELECT digest FROM input_links)"), 0);
    assert_eq!(count("SELECT count(*) FROM input_members WHERE digest NOT IN (SELECT digest FROM input_links)"), 0);
}
