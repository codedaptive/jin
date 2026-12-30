// codechi:test zit
mod support;

use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, ENV, GROUP};
use cjin_store::{BuildReads, CallerEnv, CallerEnvValue::Digest, History, Inventories, Observations, OpenError, Receipts, SavedRun, SetAside, Store, UnreadKind};
use cjin_store_db::{open_store, store_path};
use rusqlite::{types::Value, Connection, OpenFlags};
use std::collections::BTreeMap;
use std::path::Path;
use support::mark_version;
#[test]
fn a_failed_open_after_the_set_aside_still_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("proof.db");
    let new = dir.path().join("proof.2.db");
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_run(&support::run("k", "pass", &[Row::new(ENV, "SECRET_A", RAW)]), &[]).unwrap();
    drop(db);
    let sql = Connection::open(&old).unwrap();
    sql.execute_batch("INSERT OR REPLACE INTO inventory_rows VALUES ('legacy','k','env','SECRET_A','hunter2-raw-value');").unwrap();
    mark_version(&sql, 10);
    drop(sql);
    assert!(std::fs::read(&old).unwrap().windows(RAW.len()).any(|window| window == RAW.as_bytes()));
    std::fs::create_dir(dir.path().join("proof.2.open-lock")).unwrap();

    let error = match open_store(dir.path(), "proof", "proof", Write) {
        Err(error) => error,
        Ok(_) => panic!("opening the new store should fail"),
    };
    assert_eq!(error.set_aside(), Some(&SetAside { old: old.clone(), new }));
    match assert_failed_rewrites(&error, &["a", "legacy"]) {
        OpenError::AfterSetAside { error: inner, .. } => {
            assert!(matches!(inner.as_ref(), OpenError::Unreadable(_)));
            assert_eq!(error.to_string(), inner.to_string());
            assert!(error.to_string().contains("proof.2.open-lock"));
        }
        other => panic!("expected AfterSetAside, got {other:?}"),
    }
    assert_eq!(version(&old), 10);
    assert!(!std::fs::read(&old).unwrap().windows(RAW.len()).any(|window| window == RAW.as_bytes()));
    let sql = Connection::open(&old).unwrap();
    let value: String = sql.query_row("SELECT hash FROM inventory_rows WHERE source='legacy' AND name='SECRET_A'", [], |row| row.get(0)).unwrap();
    assert_eq!(value, DIGEST);
}

use support::VERSION;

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

fn seed_line_store(path: &Path, number: i64, saved: bool) -> Option<String> {
    let seed = tempfile::tempdir().unwrap();
    let db = open_store(seed.path(), "proof", "proof", Write).unwrap();
    let id = saved.then(|| db.save_run(&support::run("kept", "pass", &[]), &[]).unwrap());
    drop(db);
    let source = store_path(seed.path(), "proof");
    if number != VERSION {
        let sql = Connection::open(&source).unwrap();
        if number < 17 { sql.execute_batch("ALTER TABLE version_sets DROP COLUMN root;").unwrap(); }
        if number < 19 { sql.execute_batch("ALTER TABLE observations DROP COLUMN build;").unwrap(); }
        if number < 20 { sql.execute_batch("ALTER TABLE observations DROP COLUMN reason;").unwrap(); }
        if number <= 11 { sql.execute_batch("ALTER TABLE crate_builds DROP COLUMN time;").unwrap(); }
        if number <= 13 { sql.execute_batch("DROP TABLE build_writes;").unwrap(); }
        if number < 16 { sql.execute_batch("DROP TABLE store_identity;").unwrap(); }
        if number < 15 {
            sql.execute_batch("ALTER TABLE calls DROP COLUMN folder;
                ALTER TABLE calls DROP COLUMN head;
                ALTER TABLE calls DROP COLUMN kind;
                ALTER TABLE calls DROP COLUMN last_write;").unwrap();
        }
        mark_version(&sql, number);
    }
    std::fs::rename(source, path).unwrap();
    id
}

fn database_line_wal_store_case(number: i64, mode: ccsrv_db::OpenMode) {
    let seed = tempfile::tempdir().unwrap();
    let source = seed.path().join("seed.db");
    seed_line_store(&source, number, false);
    let writer_dir = tempfile::tempdir().unwrap();
    let writer_path = writer_dir.path().join("writer.db");
    let dir = tempfile::tempdir().unwrap();
    let first = store_path(dir.path(), "proof");
    let wal = dir.path().join("proof.db-wal");
    let second = dir.path().join("proof.2.db");
    let writer = Connection::open(&writer_path).unwrap();
    writer.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0;").unwrap();
    writer.execute("ATTACH DATABASE ?1 AS seed", [source.to_str().unwrap()]).unwrap();
    let objects: Vec<(String, String, String)> = writer.prepare(
        "SELECT type, name, sql FROM seed.sqlite_master WHERE type IN ('table','index') AND sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY type DESC"
    ).unwrap().query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).unwrap().map(Result::unwrap).collect();
    writer.execute_batch("BEGIN;").unwrap();
    for (kind, name, sql) in objects {
        writer.execute_batch(&sql).unwrap();
        if kind == "table" {
            let quoted = name.replace('"', "\"\"");
            writer.execute_batch(&format!("INSERT INTO main.\"{quoted}\" SELECT * FROM seed.\"{quoted}\";")).unwrap();
        }
    }
    writer.execute_batch("COMMIT;").unwrap();
    let fixture_version: i64 = writer.query_row(
        "SELECT version FROM main._storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)
    ).unwrap();
    assert_eq!(fixture_version, number);
    let before_wal = std::fs::read(writer_dir.path().join("writer.db-wal")).unwrap();
    assert!(!before_wal.is_empty());
    std::fs::write(&first, []).unwrap();
    std::fs::write(&wal, &before_wal).unwrap();

    let opened = open_store(dir.path(), "proof", "proof", mode);
    assert!(opened.is_err());
    let error = opened.err().unwrap();
    assert_eq!(error.set_aside(), None);
    assert!(matches!(error, OpenError::Unreadable(_)), "expected Unreadable, got {error:?}");
    assert!(!second.exists());
    assert!(std::fs::read(&first).unwrap().is_empty());
    assert_eq!(std::fs::read(&wal).unwrap(), before_wal);
    drop(writer);
}

macro_rules! database_line_wal_store_cases {
    ($($name:ident: $version:expr, $mode:expr);+ $(;)?) => {$ (
        #[test]
        fn $name() { database_line_wal_store_case($version, $mode); }
    )+};
}

database_line_wal_store_cases! {
    database_line_leaves_a_store_held_only_in_its_wal_current_read_only: VERSION, ReadOnly;
    database_line_leaves_a_store_held_only_in_its_wal_current_write: VERSION, Write;
    database_line_leaves_a_store_held_only_in_its_wal_old_write: 21, Write;
}

#[test]
fn database_line_replaces_tableless_wal_database_and_sidecars() {
    let dir = tempfile::tempdir().unwrap();
    let first = store_path(dir.path(), "proof");
    let wal = dir.path().join("proof.db-wal");
    let shm = dir.path().join("proof.db-shm");
    let sql = Connection::open(&first).unwrap();
    sql.execute_batch("PRAGMA journal_mode=WAL;").unwrap();
    let tables: i64 = sql.query_row("SELECT count(*) FROM sqlite_master WHERE type='table'", [], |row| row.get(0)).unwrap();
    assert_eq!(tables, 0);
    drop(sql);
    assert!(!std::fs::read(&first).unwrap().is_empty());
    std::fs::write(&wal, b"old empty database wal").unwrap();
    std::fs::write(&shm, b"old empty database shm").unwrap();

    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    assert_eq!(db.set_aside(), None);
    assert_eq!(version(&first), VERSION);
    assert!(!dir.path().join("proof.2.db").exists());
    drop(db);
    if let Ok(bytes) = std::fs::read(&wal) { assert_ne!(bytes, b"old empty database wal"); }
    if let Ok(bytes) = std::fs::read(&shm) { assert_ne!(bytes, b"old empty database shm"); }
}

#[test]
fn database_line_rejects_table_at_schema_zero_with_wal() {
    let dir = tempfile::tempdir().unwrap();
    let first = store_path(dir.path(), "proof");
    let wal = dir.path().join("proof.db-wal");
    let leftover = dir.path().join("proof.new.db");
    let writer = Connection::open(&first).unwrap();
    writer.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE bare (value TEXT);").unwrap();
    std::fs::write(&leftover, b"leave this file alone").unwrap();
    let before_main = std::fs::read(&first).unwrap();
    let before_wal = std::fs::read(&wal).unwrap();
    assert!(!before_wal.is_empty());

    let opened = open_store(dir.path(), "proof", "proof", Write);
    assert!(opened.is_err(), "a table at schema zero is unknown");
    assert!(opened.err().unwrap().set_aside().is_none());
    assert_eq!(std::fs::read(&first).unwrap(), before_main);
    assert_eq!(std::fs::read(&wal).unwrap(), before_wal);
    assert_eq!(std::fs::read(&leftover).unwrap(), b"leave this file alone");
    assert!(!dir.path().join("proof.2.db").exists());
    drop(writer);
}

#[test]
fn database_line_sets_aside_only_the_last_old_store() {
    let mut failed = Vec::new();
    for (case, first_exists, second_empty) in [
        ("two old stores", true, false),
        ("gap before old store", false, false),
        ("empty second file", true, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let first = store_path(dir.path(), "proof");
            let second = dir.path().join("proof.2.db");
            let third = dir.path().join("proof.3.db");
            if first_exists { seed_line_store(&first, 20, false); }
            if second_empty { std::fs::write(&second, []).unwrap(); }
            else { seed_line_store(&second, 20, false); }
            let old = if second_empty { &first } else { &second };
            let new = if second_empty { &second } else { &third };
            let before_old = std::fs::read(old).unwrap();
            let before_first = first_exists.then(|| std::fs::read(&first).unwrap());

            let opened = open_store(dir.path(), "proof", "proof", Write);
            assert!(opened.is_ok(), "{case} must open a current store");
            let db = opened.unwrap();
            assert_eq!(db.set_aside(), Some(SetAside { old: old.clone(), new: new.clone() }));
            assert_eq!(version(new), VERSION);
            assert!(!std::fs::read(new).unwrap().is_empty());
            drop(db);
            assert_eq!(std::fs::read(old).unwrap(), before_old);
            if let Some(before) = before_first { assert_eq!(std::fs::read(&first).unwrap(), before); }
            else { assert!(!first.exists()); }
            if second_empty { assert!(!third.exists()); }
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn database_line_uses_existing_current_store_instead_of_creating_another() {
    let mut failed = Vec::new();
    for (case, gap, read_only) in [
        ("older stores", false, false),
        ("gap before current store", true, false),
        ("read-only gap before current store", true, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let first = store_path(dir.path(), "proof");
            let second = dir.path().join("proof.2.db");
            let third = dir.path().join("proof.3.db");
            if !gap {
                seed_line_store(&first, 10, false);
                seed_line_store(&second, 20, false);
            }
            let id = seed_line_store(if gap { &second } else { &third }, VERSION, true).unwrap();
            let before = (!gap).then(|| [std::fs::read(&first).unwrap(), std::fs::read(&second).unwrap()]);
            let before_current = read_only.then(|| std::fs::read(&second).unwrap());

            let opened = open_store(dir.path(), "proof", "proof", if read_only { ReadOnly } else { Write });
            assert!(opened.is_ok(), "{case} must open the current store");
            let db = opened.unwrap();
            assert_eq!(db.set_aside(), None);
            assert_eq!(support::read(&db.observations_of(&["a".into()]).unwrap()[&("a".into(), "kept".into())])[0].id, id);
            drop(db);
            if let Some(before) = before {
                assert!(!dir.path().join("proof.4.db").exists());
                assert_eq!(std::fs::read(&first).unwrap(), before[0]);
                assert_eq!(std::fs::read(&second).unwrap(), before[1]);
            } else {
                assert!(!first.exists());
                assert!(!third.exists());
                if let Some(before) = before_current { assert_eq!(std::fs::read(&second).unwrap(), before); }
            }
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn database_line_uses_current_store_after_a_missing_number() {
    let dir = tempfile::tempdir().unwrap();
    let first = store_path(dir.path(), "proof");
    let second = dir.path().join("proof.2.db");
    let third = dir.path().join("proof.3.db");
    seed_line_store(&first, 20, false);
    let id = seed_line_store(&third, VERSION, true).unwrap();
    let before = std::fs::read(&first).unwrap();

    let opened = open_store(dir.path(), "proof", "proof", Write);
    assert!(opened.is_ok(), "the current store after a gap must open");
    let db = opened.unwrap();
    assert_eq!(db.set_aside(), None);
    assert_eq!(support::read(&db.observations_of(&["a".into()]).unwrap()[&("a".into(), "kept".into())])[0].id, id);
    drop(db);
    assert!(!second.exists());
    assert!(!dir.path().join("proof.4.db").exists());
    assert_eq!(std::fs::read(&first).unwrap(), before);
}

#[test]
fn database_line_uses_current_store_after_an_empty_file() {
    let dir = tempfile::tempdir().unwrap();
    let first = store_path(dir.path(), "proof");
    let second = dir.path().join("proof.2.db");
    std::fs::write(&first, []).unwrap();
    let id = seed_line_store(&second, VERSION, true).unwrap();

    let opened = open_store(dir.path(), "proof", "proof", Write);
    assert!(opened.is_ok(), "the current store after an empty file must open");
    let db = opened.unwrap();
    assert_eq!(db.set_aside(), None);
    assert_eq!(support::read(&db.observations_of(&["a".into()]).unwrap()[&("a".into(), "kept".into())])[0].id, id);
    drop(db);
    assert_eq!(std::fs::metadata(&first).unwrap().len(), 0);
    assert!(!dir.path().join("proof.3.db").exists());
}

macro_rules! database_line_leftover_creation_cases {
    ($($name:ident: $sidecars:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            let first = store_path(dir.path(), "proof");
            let making = dir.path().join("proof.new.db");
            let wal = dir.path().join("proof.new.db-wal");
            let shm = dir.path().join("proof.new.db-shm");
            std::fs::write(&making, b"interrupted creation").unwrap();
            if $sidecars {
                std::fs::write(&wal, b"interrupted wal").unwrap();
                std::fs::write(&shm, b"interrupted shm").unwrap();
            }

            let opened = open_store(dir.path(), "proof", "proof", Write);
            assert!(opened.is_ok(), "an interrupted creation must be replaced");
            let db = opened.unwrap();
            assert_eq!(db.set_aside(), None);
            drop(db);
            assert_eq!(version(&first), VERSION);
            assert!(!making.exists());
            assert!(!wal.exists());
            assert!(!shm.exists());
        }
    )+};
}

database_line_leftover_creation_cases! {
    database_line_replaces_leftover_creation: false,
    database_line_replaces_leftover_creation_with_sidecars: true,
}

#[cfg(unix)]
macro_rules! database_line_symlink_cases {
    ($($name:ident: $target_exists:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            let elsewhere = tempfile::tempdir().unwrap();
            let link = store_path(dir.path(), "proof");
            let target = elsewhere.path().join("target.db");
            if $target_exists { seed_line_store(&target, VERSION, false); }
            let before = std::fs::read(&target).ok();
            std::os::unix::fs::symlink(&target, &link).unwrap();

            let opened = open_store(dir.path(), "proof", "proof", Write);
            assert!(opened.is_err(), "a symlink is not a store file");
            assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
            assert_eq!(std::fs::read_link(&link).unwrap(), target);
            if $target_exists {
                assert_eq!(std::fs::read(&target).ok(), before);
            } else {
                assert!(std::fs::symlink_metadata(&target).is_err());
            }
            assert!(!dir.path().join("proof.2.db").exists());
        }
    )+};
}

#[cfg(unix)]
database_line_symlink_cases! {
    database_line_rejects_dangling_symlink: false,
    database_line_rejects_symlink_to_existing_file: true,
}

#[test]
fn database_line_rejects_unknown_schema_without_writing() {
    let mut failed = Vec::new();
    for number in [0, 12, 23] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let first = store_path(dir.path(), "proof");
            let second = dir.path().join("proof.2.db");
            seed_line_store(&first, 20, false);
            if number == 0 {
                Connection::open(&second).unwrap().execute_batch("CREATE TABLE bare (value TEXT);").unwrap();
            } else {
                seed_line_store(&second, number, false);
            }
            let before = [std::fs::read(&first).unwrap(), std::fs::read(&second).unwrap()];
            let opened = open_store(dir.path(), "proof", "proof", Write);
            assert!(opened.is_err(), "unknown schema {number} must fail");
            let error = match opened {
                Ok(_) => unreachable!(),
                Err(error) => error,
            };
            assert_eq!(error.set_aside(), None);
            assert!(!dir.path().join("proof.3.db").exists());
            assert_eq!(std::fs::read(&first).unwrap(), before[0]);
            assert_eq!(std::fs::read(&second).unwrap(), before[1]);
        });
        if result.is_err() { failed.push(number); }
    }
    assert!(failed.is_empty(), "failed schemas: {failed:?}");
}

#[test]
fn database_line_rejects_unknown_first_schema_without_writing() {
    let mut failed = Vec::new();
    for number in [0, 12, 23] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let first = store_path(dir.path(), "proof");
            let second = dir.path().join("proof.2.db");
            if number == 0 {
                Connection::open(&first).unwrap().execute_batch("CREATE TABLE bare (value TEXT);").unwrap();
            } else {
                seed_line_store(&first, number, false);
            }
            let before = std::fs::read(&first).unwrap();
            let opened = open_store(dir.path(), "proof", "proof", Write);
            assert!(opened.is_err(), "unknown schema {number} must fail");
            let error = match opened {
                Ok(_) => unreachable!(),
                Err(error) => error,
            };
            assert_eq!(error.set_aside(), None, "schema {number}");
            assert!(!second.exists(), "schema {number}");
            assert_eq!(std::fs::read(&first).unwrap(), before, "schema {number}");
        });
        if result.is_err() { failed.push(number); }
    }
    assert!(failed.is_empty(), "failed schemas: {failed:?}");
}

#[test]
fn database_line_read_only_without_current_store_is_missing() {
    let mut failed = Vec::new();
    for (case, gap) in [("older stores", false), ("gap before old store", true)] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let first = store_path(dir.path(), "proof");
            let second = dir.path().join("proof.2.db");
            let third = dir.path().join("proof.3.db");
            if !gap { seed_line_store(&first, 20, false); }
            seed_line_store(&second, 19, false);
            let before_first = (!gap).then(|| std::fs::read(&first).unwrap());
            let before_second = std::fs::read(&second).unwrap();

            let error = match open_store(dir.path(), "proof", "proof", ReadOnly) {
                Ok(_) => panic!("a line without a current store must read empty"),
                Err(error) => error,
            };
            assert_eq!(error, OpenError::Missing(third.clone()));
            assert_eq!(error.set_aside(), None);
            assert!(!third.exists());
            if let Some(before) = before_first { assert_eq!(std::fs::read(&first).unwrap(), before); }
            else { assert!(!first.exists()); }
            assert_eq!(std::fs::read(&second).unwrap(), before_second);
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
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
    mark_version(&Connection::open(&old).unwrap(), 10);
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
            let id = db.save_run(&SavedRun { group: Some(("g", "v", &env_rows)), ..support::run("k", "pass", &run_rows) }, &[]).unwrap();
            let receipt = Receipt::new("repo".into(), "zut".into(), "h".into(), Default::default(), Default::default(),
                vec![HeldTest { test: "a".into(), result: id, outcome: "pass".into() }], vec![]).unwrap();
            let env: CallerEnv = [("SECRET_A".into(), Digest(RAW.into())), ("B".into(), Digest("-".into()))].into();
            db.save_receipt_with_config(&receipt, &env, "cfg1").unwrap();
            db.save_inventory_needing("source", "inventory", &env_rows, &["a".into()], &[], None, &[("a".into(), "tests/a.py".into())]).unwrap();
            db.save_build_reads("unit", "artifact", &env_rows).unwrap();
            db.save_finding("error", "a", &[], "finding").unwrap();
            db.save_pending("a", "pending", &[]).unwrap();
            db.save_run(&SavedRun { test: "b", ..support::run("forgotten", "error", &[]) }, &[]).unwrap();
            assert_eq!(db.forget_test("b", &["forgotten".into()], Some("reason")).unwrap(), 1);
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
            mark_version(&sql, number);
            drop(sql);
            let mut expected = content(&old);
            for (_, rows) in expected.values_mut() {
                for row in rows.iter_mut() { *row = row.replace(RAW, DIGEST); }
                rows.sort();
            }
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            assert_eq!(db.set_aside(), Some(SetAside { old: old.clone(), new: new.clone() }));
            assert_eq!(version(&old), number);
            assert_eq!(content(&old), expected);
            assert_eq!(version(&new), VERSION);
            assert!(db.observations_of(&["a".into()]).unwrap().is_empty());
            let named: Vec<_> = db.unread_calls().into_iter()
                .filter_map(|unread| match &unread.kind {
                    UnreadKind::EnvDigestRewritten { variable } => Some((unread.name.clone(), variable.clone(), unread.to_string())),
                    _ => None,
                }).collect();
            assert!(!named.is_empty());
            assert!(named.iter().all(|(_, variable, line)| variable == "SECRET_A" && !line.contains(RAW) && !line.contains(DIGEST)));
            assert_eq!(named.iter().any(|(name, ..)| name == "input block 99"), number >= 2);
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
fn old_stores_name_missing_environment_value_without_changing_it() {
    let dir = tempfile::tempdir().unwrap();
    let old = store_path(dir.path(), "proof");
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let sql = Connection::open(&old).unwrap();
    sql.execute_batch("DROP TABLE inventory_rows;
        CREATE TABLE inventory_rows (source TEXT NOT NULL, key TEXT NOT NULL, kind TEXT NOT NULL,
            name TEXT NOT NULL, hash TEXT, PRIMARY KEY (source, key, kind, name));
        INSERT INTO inventory_rows VALUES ('legacy', 'k', 'env', 'MISSING_VARIABLE', NULL);").unwrap();
    drop(sql);
    mark_version(&Connection::open(&old).unwrap(), 10);

    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(&old).unwrap();
    let row: (String, String, String, String, Value) = sql.query_row(
        "SELECT source, key, kind, name, hash FROM inventory_rows", [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
    ).unwrap();
    assert_eq!(row, ("legacy".into(), "k".into(), "env".into(), "MISSING_VARIABLE".into(), Value::Null));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::StoredRecord { meaning: "it is left as it is." });
    assert!(unread[0].reason.contains("no value"), "{unread:?}");
    assert!(!unread[0].to_string().contains("unset"));
}

#[test]
fn old_stores_keep_encoded_rows_as_a_blob_and_name_only_the_value_rewritten() {
    let dir = tempfile::tempdir().unwrap();
    let old = store_path(dir.path(), "proof");
    seed_line_store(&old, 10, false);
    let sql = Connection::open(&old).unwrap();
    let data = format!(r#"[["file","src/a.rs","unchanged"],["env","A","{RAW}"],["env","B","-"]]"#);
    sql.execute("INSERT INTO input_blocks (id, data) VALUES (77, ?1)", [data.as_bytes()]).unwrap();
    drop(sql);

    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(&old).unwrap();
    let saved: Value = sql.query_row("SELECT data FROM input_blocks WHERE id=77", [], |row| row.get(0)).unwrap();
    assert_eq!(saved, Value::Blob(data.replace(RAW, DIGEST).into_bytes()));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "input block 77");
    assert_eq!(unread[0].kind, UnreadKind::EnvDigestRewritten { variable: "A".into() });
}

#[test]
fn old_stores_name_undecodable_blob_without_changing_it() {
    let dir = tempfile::tempdir().unwrap();
    let old = store_path(dir.path(), "proof");
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let sql = Connection::open(&old).unwrap();
    sql.execute("INSERT INTO input_blocks (id, data) VALUES (?1, ?2)",
        rusqlite::params![77, vec![0xff_u8, 0xfe]]).unwrap();
    drop(sql);
    mark_version(&Connection::open(&old).unwrap(), 10);

    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(&old).unwrap();
    let row: (i64, Value) = sql.query_row("SELECT id, data FROM input_blocks", [],
        |row| Ok((row.get(0)?, row.get(1)?))).unwrap();
    assert_eq!(row, (77, Value::Blob(vec![0xff, 0xfe])));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::StoredRecord { meaning: "it is left as it is." });
    assert!(matches!(unread[0].reason.as_str(), "its rows cannot be read" | "its rows cannot be decoded"), "{unread:?}");
}

fn assert_failed_rewrites<'a>(error: &'a OpenError, expected: &[&str]) -> &'a OpenError {
    let OpenError::WithUnread { error: fault, .. } = error else { panic!("expected rewrite feedback") };
    let mut owners = Vec::new();
    for notice in error.unread_calls() {
        assert_eq!(notice.kind, UnreadKind::EnvDigestRewritten { variable: "SECRET_A".into() });
        owners.push(notice.name.as_str());
        let line = notice.to_string();
        assert!(!line.contains(RAW) && !line.contains(DIGEST));
        assert!(!notice.reason.contains(RAW) && !notice.reason.contains(DIGEST));
    }
    owners.sort_unstable();
    assert_eq!(owners, expected);
    let displayed = error.to_string();
    assert_eq!(displayed, fault.to_string());
    assert!(!displayed.contains("SECRET_A") && !displayed.contains(RAW) && !displayed.contains(DIGEST));
    fault
}

#[test]
fn old_stores_failed_open_after_the_set_aside_still_names_it() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("proof.db");
    let new = dir.path().join("proof.2.db");
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let sql = Connection::open(&old).unwrap();
    sql.execute_batch("INSERT OR REPLACE INTO inventory_rows VALUES ('legacy','k','env','SECRET_A','hunter2-raw-value');").unwrap();
    mark_version(&sql, 10);
    drop(sql);
    assert!(std::fs::read(&old).unwrap().windows(b"hunter2-raw-value".len()).any(|window| window == b"hunter2-raw-value"));
    std::fs::create_dir(dir.path().join("proof.2.open-lock")).unwrap();

    let error = match open_store(dir.path(), "proof", "proof", Write) {
        Err(error) => error,
        Ok(_) => panic!("opening the new store should fail"),
    };
    assert_eq!(error.set_aside(), Some(&SetAside { old: old.clone(), new }));
    match assert_failed_rewrites(&error, &["legacy"]) {
        OpenError::AfterSetAside { error: inner, .. } => {
            assert!(matches!(inner.as_ref(), OpenError::Unreadable(_)));
            assert_eq!(error.to_string(), inner.to_string());
            assert!(error.to_string().contains("proof.2.open-lock"));
        }
        other => panic!("expected AfterSetAside, got {other:?}"),
    }
    assert_eq!(version(&old), 10);
    assert!(!std::fs::read(&old).unwrap().windows(b"hunter2-raw-value".len()).any(|window| window == b"hunter2-raw-value"));
    let sql = Connection::open(&old).unwrap();
    let value: String = sql.query_row("SELECT hash FROM inventory_rows WHERE source='legacy' AND name='SECRET_A'", [], |row| row.get(0)).unwrap();
    assert_eq!(value, DIGEST);
    drop(sql);
}

#[test]
fn old_stores_failed_live_open_names_committed_env_rewrite_once() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let sql = Connection::open(&path).unwrap();
    sql.execute_batch("INSERT INTO env_digest_pending (slot) VALUES (0);
        INSERT INTO receipt_caller_env (receipt, name, value) VALUES ('receipt', 'SECRET_A', 'hunter2-raw-value');
        CREATE TRIGGER fail_pending_delete BEFORE DELETE ON env_digest_pending
        WHEN OLD.slot = 1 BEGIN SELECT RAISE(ABORT, 'pending delete blocked'); END;").unwrap();
    drop(sql);
    let error = match open_store(dir.path(), "proof", "proof", Write) {
        Err(error) => error,
        Ok(_) => panic!("pending deletion must fail"),
    };
    assert!(matches!(assert_failed_rewrites(&error, &["receipt"]), OpenError::Unreadable(_)));
    assert!(error.to_string().contains("pending delete blocked"));
    assert_eq!(error.set_aside(), None);
    let sql = Connection::open(&path).unwrap();
    let value: String = sql.query_row("SELECT value FROM receipt_caller_env WHERE name='SECRET_A'", [], |row| row.get(0)).unwrap();
    assert_eq!(value, DIGEST);
    sql.execute_batch("DROP TRIGGER fail_pending_delete;").unwrap();
    drop(sql);
    let retry = open_store(dir.path(), "proof", "proof", Write).unwrap();
    assert!(!retry.unread_calls().iter().any(|item| matches!(&item.kind, UnreadKind::EnvDigestRewritten { variable } if variable == "SECRET_A")));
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
            db.save_run(&support::run("old", "pass", &[]), &[]).unwrap();
            drop(db);
            mark_version(&Connection::open(&old).unwrap(), number);
            let before = std::fs::read(&old).unwrap();
            assert!(matches!(open_store(dir.path(), "proof", "proof", ReadOnly), Err(OpenError::Missing(path)) if path == new));
            assert_eq!(std::fs::read(&old).unwrap(), before);
            assert!(!new.exists());
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let id = db.save_run(&support::run("new", "pass", &[]), &[]).unwrap();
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
            db.save_run(&support::run("k", "pass", &[]), &[]).unwrap();
            drop(db);
            mark_version(&Connection::open(&old).unwrap(), number);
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
fn written_older_schemas_are_set_aside_without_changing_records() {
    let mut failed = Vec::new();
    for (number, pending) in [(11, false), (13, false), (14, false), (15, false), (16, false),
        (17, false), (19, false), (20, false), (20, true), (21, false)] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let old = store_path(dir.path(), "proof");
            let new = dir.path().join("proof.2.db");
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            db.save_run(&support::run("k", "pass", &[]), &[]).unwrap();
            drop(db);
            let sql = Connection::open(&old).unwrap();
            if number == 20 {
                sql.execute("INSERT INTO registration_rows VALUES (?1,?2,?3,?4,?5)",
                    ["legacy", "k", ENV, "SECRET_A", if pending { RAW } else { DIGEST }]).unwrap();
            }
            if pending {
                sql.execute("INSERT INTO env_digest_pending (slot) VALUES (1)", []).unwrap();
            }
            if number < 17 { sql.execute_batch("ALTER TABLE version_sets DROP COLUMN root;").unwrap(); }
            if number < 19 { sql.execute_batch("ALTER TABLE observations DROP COLUMN build;").unwrap(); }
            if number < 20 { sql.execute_batch("ALTER TABLE observations DROP COLUMN reason;").unwrap(); }
            if number == 11 { sql.execute_batch("ALTER TABLE crate_builds DROP COLUMN time;").unwrap(); }
            if number <= 13 { sql.execute_batch("DROP TABLE build_writes;").unwrap(); }
            if number < 16 { sql.execute_batch("DROP TABLE store_identity;").unwrap(); }
            if number < 15 {
                sql.execute_batch("ALTER TABLE calls DROP COLUMN folder;
                    ALTER TABLE calls DROP COLUMN head;
                    ALTER TABLE calls DROP COLUMN kind;
                    ALTER TABLE calls DROP COLUMN last_write;").unwrap();
            }
            mark_version(&sql, number);
            drop(sql);
            let before = content(&old);
            assert_eq!(before["observations"].1.len(), 1);
            let bytes = std::fs::read(&old).unwrap();
            assert!(matches!(open_store(dir.path(), "proof", "proof", ReadOnly), Err(OpenError::Missing(path)) if path == new));
            assert_eq!(std::fs::read(&old).unwrap(), bytes);
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            assert_eq!(db.set_aside(), Some(SetAside { old: old.clone(), new: new.clone() }));
            assert!(db.observations_of(&["a".into()]).unwrap().is_empty());
            assert_eq!(version(&new), VERSION);
            drop(db);
            assert!(old.exists());
            assert_eq!(version(&old), number);
            let mut expected = before;
            if pending {
                let rows = &mut expected.get_mut("registration_rows").unwrap().1;
                for row in rows.iter_mut() {
                    *row = row.replace(RAW, &cjin_rows::env_digest(Some(RAW.as_bytes())));
                }
                rows.sort();
            } else {
                assert_eq!(std::fs::read(&old).unwrap(), bytes);
            }
            assert_eq!(content(&old), expected);
            let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
            assert_eq!(db.set_aside(), None);
            assert!(db.observations_of(&["a".into()]).unwrap().is_empty());
        });
        if result.is_err() { failed.push(format!("version {number}, pending {pending}")); }
    }
    assert!(failed.is_empty(), "failed cases: {}", failed.join(", "));
}
