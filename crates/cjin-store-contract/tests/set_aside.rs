// codechi:test zit
mod support;

use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, ENV, GROUP};
use cjin_store::{BuildReads, CallerEnv, CallerEnvValue::Digest, History, Inventories, Observations, OpenError, Receipts, SavedRun, SetAside, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::{types::Value, Connection, OpenFlags};
use std::collections::BTreeMap;
use std::path::Path;

const RAW: &str = "hunter2-raw-value";
const DIGEST: &str = "9c693ac051d9fc2c70e629b2eeb5d181a9abb88e6bebe7babb3030957098073a";

fn version(path: &Path) -> i64 {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
        .query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)).unwrap()
}

fn content(path: &Path) -> BTreeMap<String, (Option<String>, Vec<String>)> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let tables: Vec<(String, Option<String>)> = db.prepare(
        "SELECT name, sql FROM sqlite_master WHERE type='table' ORDER BY name"
    ).unwrap().query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
    tables.into_iter().map(|(name, schema)| {
        let quoted = name.replace('"', "\"\"");
        let mut statement = db.prepare(&format!("SELECT * FROM \"{quoted}\"")).unwrap();
        let columns = statement.column_count();
        let mut rows: Vec<String> = statement.query_map([], |row| {
            let values: Result<Vec<Value>, _> = (0..columns).map(|i| row.get(i)).collect();
            Ok(format!("{:?}", values?))
        }).unwrap().map(Result::unwrap).collect();
        rows.sort();
        (name, (schema, rows))
    }).collect()
}

fn mark_version(path: &Path, version: i64) {
    let sql = Connection::open(path).unwrap();
    sql.execute("UPDATE _storagekit_migrations SET version=?1 WHERE kit_id='ccjin'", [version]).unwrap();
    sql.execute_batch("DROP TABLE IF EXISTS env_digest_pending;").unwrap();
}

#[test]
fn fresh_stores_have_no_set_aside() {
    support::both(|store| assert_eq!(store.set_aside(), None));
}

#[test]
fn memory_and_database_answer_the_same_set_aside() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("proof.db");
    let new = dir.path().join("proof.2.db");
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    mark_version(&old, 10);
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    assert_eq!(db.set_aside(), Some(SetAside { old: old.clone(), new: new.clone() }));
    let memory = store_memory::Memory::default().with_set_aside(SetAside { old, new });
    assert_eq!(memory.set_aside(), db.set_aside());
}

#[test]
fn old_stores_are_set_aside_with_only_env_values_digested() {
    let mut failed = Vec::new();
    for number in 1..=10 {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let old = store_path(dir.path(), "proof");
            let new = dir.path().join("proof.2.db");
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let env_rows = [Row::new(ENV, "SECRET_A", RAW), Row::new(ENV, "B", "-")];
            let run_rows = [env_rows[0].clone(), env_rows[1].clone(), Row::new(GROUP, "g", "v")];
            let id = db.save_run(&SavedRun { group: Some(("g", "v", &env_rows)), ..support::run("k", "pass", &run_rows) }).unwrap();
            let receipt = Receipt::new("repo".into(), "zut".into(), "h".into(), Default::default(), Default::default(),
                vec![HeldTest { test: "a".into(), result: id, outcome: "pass".into() }], vec![]).unwrap();
            let env: CallerEnv = [("SECRET_A".into(), Digest(RAW.into())), ("B".into(), Digest("-".into()))].into();
            db.save_receipt_with_config(&receipt, &env, "cfg1").unwrap();
            db.save_inventory_needing("source", "inventory", &env_rows, &["a".into()], &[], None).unwrap();
            db.save_build_reads("unit", "artifact", &env_rows).unwrap();
            db.save_finding("error", "a", &[], "finding").unwrap();
            db.save_pending("a", "pending", &[]).unwrap();
            db.save_run(&SavedRun { test: "b", ..support::run("forgotten", "fail", &[]) }).unwrap();
            db.forget_test("b", &["forgotten".into()], Some("reason")).unwrap();
            drop(db);
            let sql = Connection::open(&old).unwrap();
            sql.execute_batch("INSERT OR REPLACE INTO inventory_rows VALUES ('legacy','k','env','SECRET_A','hunter2-raw-value');
                INSERT OR REPLACE INTO registration_rows VALUES ('legacy','k','env','SECRET_A','hunter2-raw-value');
                INSERT OR REPLACE INTO paths VALUES ('env','SECRET_A','hunter2-raw-value','legacy','k');
                INSERT OR REPLACE INTO row_hashes VALUES ('env','SECRET_A','hunter2-raw-value');
                INSERT OR REPLACE INTO groups VALUES ('legacy','v','env','SECRET_A','hunter2-raw-value');
                INSERT OR REPLACE INTO inventory_rows VALUES ('legacy','k','env','B','-');
                INSERT OR REPLACE INTO registration_rows VALUES ('legacy','k','env','B','-');
                INSERT OR REPLACE INTO paths VALUES ('env','B','-','legacy','k');
                INSERT OR REPLACE INTO row_hashes VALUES ('env','B','-');
                INSERT OR REPLACE INTO groups VALUES ('legacy','v','env','B','-');").unwrap();
            if number >= 2 {
                sql.execute("INSERT INTO input_blocks (id,data) VALUES (99,?1)",
                    ["[[\"env\",\"SECRET_A\",\"hunter2-raw-value\"],[\"env\",\"B\",\"-\"]]"]).unwrap();
            }
            if number < 5 { sql.execute_batch("DELETE FROM input_members; DELETE FROM input_rows;").unwrap(); }
            if number < 10 { sql.execute_batch("DELETE FROM receipt_caller_env WHERE name <> '=config_digest';").unwrap(); }
            let receipt_count: i64 = sql.query_row("SELECT count(*) FROM receipts", [], |row| row.get(0)).unwrap();
            assert_eq!(receipt_count, 1);
            let config: String = sql.query_row("SELECT value FROM receipt_caller_env WHERE name='=config_digest'", [], |row| row.get(0)).unwrap();
            assert_eq!(config, "cfg1");
            drop(sql);
            mark_version(&old, number);
            let mut expected = content(&old);
            for (_, rows) in expected.values_mut() {
                for row in rows.iter_mut() { *row = row.replace(RAW, DIGEST); }
                rows.sort();
            }
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            assert_eq!(db.set_aside(), Some(SetAside { old: old.clone(), new: new.clone() }));
            assert_eq!(version(&old), number);
            assert_eq!(content(&old), expected);
            assert_eq!(version(&new), 19);
            assert!(db.observations_of(&["a".into()]).unwrap().is_empty());
            drop(db);
            for path in [old.clone(), old.with_file_name("proof.db-wal")] {
                if let Ok(bytes) = std::fs::read(path) {
                    assert!(!bytes.windows(RAW.len()).any(|window| window == RAW.as_bytes()));
                }
            }
            let bytes = std::fs::read(&old).unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            assert_eq!(db.set_aside(), None);
            drop(db);
            assert_eq!(std::fs::read(&old).unwrap(), bytes);
        });
        if result.is_err() { failed.push(format!("version {number}")); }
    }
    assert!(failed.is_empty(), "failed cases: {}", failed.join(", "));
}

#[test]
fn a_failed_open_after_the_set_aside_still_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("proof.db");
    let new = dir.path().join("proof.2.db");
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_run(&support::run("k", "pass", &[Row::new(ENV, "SECRET_A", "hunter2-raw-value")])).unwrap();
    drop(db);
    let sql = Connection::open(&old).unwrap();
    sql.execute_batch("INSERT OR REPLACE INTO inventory_rows VALUES ('legacy','k','env','SECRET_A','hunter2-raw-value');").unwrap();
    drop(sql);
    mark_version(&old, 10);
    assert!(std::fs::read(&old).unwrap().windows(b"hunter2-raw-value".len()).any(|window| window == b"hunter2-raw-value"));
    std::fs::create_dir(dir.path().join("proof.2.open-lock")).unwrap();

    let error = match open_store(dir.path(), "proof", "proof", Write) {
        Err(error) => error,
        Ok(_) => panic!("opening the new store should fail"),
    };
    assert_eq!(error.set_aside(), Some(&SetAside { old: old.clone(), new }));
    match &error {
        OpenError::AfterSetAside { error: inner, .. } => assert_eq!(error.to_string(), inner.to_string()),
        other => panic!("expected AfterSetAside, got {other:?}"),
    }
    assert_eq!(version(&old), 10);
    assert!(!std::fs::read(&old).unwrap().windows(b"hunter2-raw-value".len()).any(|window| window == b"hunter2-raw-value"));
}

#[test]
fn read_only_uses_the_new_store_without_touching_the_old_one() {
    let mut failed = Vec::new();
    for number in 1..=10 {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let old = store_path(dir.path(), "proof");
            let new = dir.path().join("proof.2.db");
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            db.save_run(&support::run("old", "pass", &[])).unwrap();
            drop(db);
            mark_version(&old, number);
            let before = std::fs::read(&old).unwrap();
            assert!(matches!(open_store(dir.path(), "proof", "proof", ReadOnly), Err(OpenError::Missing(path)) if path == new));
            assert_eq!(std::fs::read(&old).unwrap(), before);
            assert!(!new.exists());
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let id = db.save_run(&support::run("new", "pass", &[])).unwrap();
            drop(db);
            let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
            assert_eq!(db.set_aside(), None);
            assert_eq!(support::read(&db.observations_of(&["a".into()]).unwrap()[&("a".into(), "new".into())])[0].id, id);
        });
        if result.is_err() { failed.push(format!("version {number}")); }
    }
    assert!(failed.is_empty(), "failed cases: {}", failed.join(", "));
}

#[test]
fn set_aside_without_env_values_does_not_write_the_old_file() {
    let mut failed = Vec::new();
    for number in 1..=10 {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let old = store_path(dir.path(), "proof");
            let new = dir.path().join("proof.2.db");
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            db.save_run(&support::run("k", "pass", &[])).unwrap();
            drop(db);
            mark_version(&old, number);
            let before = std::fs::read(&old).unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            assert_eq!(db.set_aside(), Some(SetAside { old: old.clone(), new }));
            drop(db);
            assert_eq!(std::fs::read(&old).unwrap(), before);
        });
        if result.is_err() { failed.push(format!("version {number}")); }
    }
    assert!(failed.is_empty(), "failed cases: {}", failed.join(", "));
}

#[test]
fn kept_stores_read_in_place_and_write_at_version_nineteen() {
    let mut failed = Vec::new();
    for number in [11, 13, 14, 15, 16] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let path = store_path(dir.path(), "proof");
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let id = db.save_run(&support::run("k", "pass", &[])).unwrap();
            drop(db);
            let sql = Connection::open(&path).unwrap();
            sql.execute_batch("ALTER TABLE version_sets DROP COLUMN root; ALTER TABLE observations DROP COLUMN build;").unwrap();
            if number == 11 { sql.execute_batch("ALTER TABLE crate_builds DROP COLUMN time;").unwrap(); }
            if number == 13 { sql.execute_batch("DROP TABLE build_writes;").unwrap(); }
            if number < 15 {
                sql.execute_batch("ALTER TABLE calls DROP COLUMN folder;
                    ALTER TABLE calls DROP COLUMN head;
                    ALTER TABLE calls DROP COLUMN kind;
                    ALTER TABLE calls DROP COLUMN last_write;").unwrap();
            }
            drop(sql);
            mark_version(&path, number);
            let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
            assert_eq!(db.set_aside(), None);
            assert_eq!(version(&path), number);
            assert_eq!(support::read(&db.observations_of(&["a".into()]).unwrap()[&("a".into(), "k".into())])[0].id, id);
            drop(db);
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            assert_eq!(db.set_aside(), None);
            assert_eq!(version(&path), 19);
            assert_eq!(support::read(&db.observations_of(&["a".into()]).unwrap()[&("a".into(), "k".into())])[0].id, id);
            assert!(!dir.path().join("proof.2.db").exists());
        });
        if result.is_err() { failed.push(format!("version {number}")); }
    }
    assert!(failed.is_empty(), "failed cases: {}", failed.join(", "));
}
