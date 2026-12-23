// codechi:test zit
#[allow(dead_code)]
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, ENV, GROUP};
use cjin_store::{BuildReads, CallerEnv, CallerEnvValue::{Digest, Unset}, History, Inventories, Observations, OpenCall, Paths, Receipts, RegistrationIndex, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::both;

#[test]
fn only_the_newest_twenty_unclosed_calls_remain() {
    both(|store| {
        let first = store.start_call(101, 1001).unwrap();
        let second = store.start_call(102, 1002).unwrap();
        let third = store.start_call(103, 1003).unwrap();
        assert!(first < second && second < third);
        store.close_call(second, None).unwrap();
        store.close_call(second, None).unwrap();
        let open = store.unclosed_calls().unwrap();
        assert_eq!(open.iter().map(|c| (c.pid, c.started_ms)).collect::<Vec<_>>(), [(103, 1003), (101, 1001)]);
        assert!(open[0].id > open[1].id);
        for pid in 1..=25 {
            store.start_call(pid, i64::from(pid)).unwrap();
        }
        let open = store.unclosed_calls().unwrap();
        assert_eq!(open.len(), 20);
        assert_eq!(open.iter().map(|c| c.pid).collect::<Vec<_>>(),
            [25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6]);
    });
}

#[test]
fn closing_a_pruned_call_cannot_delete_a_later_call() {
    both(|store| {
        let a = store.start_call(1, 1).unwrap();
        let newer: Vec<_> = (3..=22).map(|pid| store.start_call(pid, i64::from(pid)).unwrap()).collect();
        assert!(store.unclosed_calls().unwrap().iter().all(|call| call.id != a));
        for id in newer {
            store.close_call(id, None).unwrap();
        }
        let b = store.start_call(2, 2).unwrap();
        assert_ne!(b, a);
        assert!(b > a);
        store.close_call(a, None).unwrap();
        assert_eq!(store.unclosed_calls().unwrap(), [OpenCall { id: b, pid: 2, started_ms: 2 }]);
    });
}

#[test]
fn version_ten_upgrade_digests_every_env_value() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let rows = [Row::new(ENV, "SECRET_A", "hunter2-raw-value"), Row::new(ENV, "B", "-")];
    let members = [rows[0].clone()];
    let run_rows = [rows[0].clone(), rows[1].clone(), Row::new(GROUP, "g", "v")];
    let id = db.save_run(&SavedRun { group: Some(("g", "v", &members)), ..support::run("k", "pass", &run_rows) }).unwrap();
    db.save_inventory_needing("source", "inventory", &rows, &["a".into()], &[], None).unwrap();
    db.save_build_reads("unit", "artifact", &rows).unwrap();
    let receipt = Receipt::new("n".into(), "zut".into(), "c".into(), Default::default(), Default::default(),
        vec![HeldTest { test: "a".into(), result: id, outcome: "pass".into() }], Default::default()).unwrap();
    let raw: CallerEnv = [("SECRET_A".into(), Digest("hunter2-raw-value".into())), ("B".into(), Digest("-".into()))].into();
    db.save_receipt_with_caller_env(&receipt, &raw).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=10 WHERE kit_id='ccjin'; DROP TABLE IF EXISTS env_digest_pending;").unwrap();
    let digest = "9c693ac051d9fc2c70e629b2eeb5d181a9abb88e6bebe7babb3030957098073a";
    let expected: CallerEnv = [("SECRET_A".into(), Digest(digest.into())), ("B".into(), Unset)].into();
    for _ in 0..2 {
        let db = open_store(dir.path(), "proof", Write).unwrap();
        let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |r| r.get(0)).unwrap();
        assert_eq!(version, support::VERSION);
        let registrations = db.registrations_of(&["a".into()]).unwrap();
        assert_eq!(cjin_store::caller_env(&registrations.by_test["a"]["k"]), expected);
        assert_eq!(db.caller_env_of_receipt(&receipt.id()).unwrap(), Some(expected.clone()));
        assert_eq!(db.groups_of(&[("g".into(), "v".into())]).unwrap().get(&("g".into(), "v".into())),
            Some(&vec![Row::new(ENV, "SECRET_A", digest)]));
        assert_eq!(cjin_store::caller_env(&db.inventories_of("source").unwrap()[0].rows), expected);
        assert_eq!(cjin_store::caller_env(&db.build_reads("unit", "artifact").unwrap().unwrap()), expected);
    }
    let tables: Vec<String> = sql.prepare("SELECT name FROM sqlite_master WHERE type='table'").unwrap()
        .query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    for table in tables {
        let quoted = table.replace('"', "\"\"");
        let columns: Vec<String> = sql.prepare(&format!("PRAGMA table_info(\"{quoted}\")")).unwrap()
            .query_map([], |r| r.get(1)).unwrap().map(Result::unwrap).collect();
        for column in columns {
            let column = column.replace('"', "\"\"");
            let count: i64 = sql.query_row(&format!("SELECT count(*) FROM \"{quoted}\" WHERE CAST(\"{column}\" AS TEXT) LIKE '%hunter2-raw-value%'"), [], |r| r.get(0)).unwrap();
            assert_eq!(count, 0, "{table}.{column}");
        }
    }
}

#[test]
fn version_seven_gains_call_records_only_on_a_writing_open() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=7 WHERE kit_id='ccjin'; DROP TABLE calls; DROP TABLE call_ids; DROP TABLE IF EXISTS env_digest_pending;").unwrap();
    let version = || sql.query_row::<i64, _, _>("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'",
        [], |row| row.get(0)).unwrap();
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert!(reader.unclosed_calls().unwrap().is_empty());
    assert_eq!(version(), 7);
    drop(reader);
    let db = open_store(dir.path(), "proof", Write).unwrap();
    assert_eq!(version(), support::VERSION);
    assert_eq!(db.start_call(101, 1001).unwrap(), 1);
    assert_eq!(db.unclosed_calls().unwrap(), [OpenCall { id: 1, pid: 101, started_ms: 1001 }]);
}

#[test]
fn version_nine_upgrade_preserves_results_and_receipts_without_caller_env() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let id = db.save_run(&support::run("k", "pass", &[])).unwrap();
    let receipt = Receipt::new("n".into(), "zut".into(), "c".into(), Default::default(), Default::default(),
        vec![HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() }], Default::default()).unwrap();
    db.save_receipt(&receipt).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("DROP TABLE IF EXISTS receipt_caller_env; DROP TABLE IF EXISTS env_digest_pending;
        UPDATE _storagekit_migrations SET version=9 WHERE kit_id='ccjin';").unwrap();
    let version = || sql.query_row::<i64, _, _>("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'",
        [], |row| row.get(0)).unwrap();
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert_eq!(reader.receipt(&receipt.id()).unwrap(), Some(receipt.clone()));
    assert_eq!(reader.caller_env_of_receipt(&receipt.id()).unwrap(), Some(Default::default()));
    assert_eq!(version(), 9);
    drop(reader);
    let db = open_store(dir.path(), "proof", Write).unwrap();
    assert_eq!(version(), support::VERSION);
    assert_eq!(db.output_for(&id).unwrap().as_deref(), Some("log"));
    assert_eq!(db.receipt(&receipt.id()).unwrap(), Some(receipt.clone()));
    assert_eq!(db.caller_env_of_receipt(&receipt.id()).unwrap(), Some(Default::default()));
    let env = [("A".into(), cjin_store::CallerEnvValue::Digest("d1".into()))].into();
    assert_eq!(db.save_receipt_with_caller_env(&receipt, &env).unwrap(), receipt.id());
    assert_eq!(db.caller_env_of_receipt(&receipt.id()).unwrap(), Some(env));
}

#[test]
fn version_eight_upgrade_preserves_results_and_receipts_as_current() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let id = db.save_run(&support::run("k1", "pass", &[])).unwrap();
    let unheld = db.save_run(&support::run("k0", "pass", &[])).unwrap();
    let receipt = Receipt::new("n".into(), "zut".into(), "c1".into(), Default::default(), Default::default(),
        vec![HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() }], Default::default()).unwrap();
    db.save_receipt(&receipt).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=8 WHERE kit_id='ccjin';
        DROP TABLE version_sets; DROP TABLE holds; DROP TABLE prune_cursor; DROP TABLE IF EXISTS env_digest_pending;
        ALTER TABLE observations DROP COLUMN versions;").unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)).unwrap();
    assert_eq!(version, support::VERSION);
    assert_eq!(db.output_for(&id).unwrap().as_deref(), Some("log"));
    assert_eq!(db.receipt(&receipt.id()).unwrap(), Some(receipt));
    let versions = [("rustc".into(), "2".into())];
    db.save_runs_made_with(&[support::run("k2", "pass", &[])], "cargo", &versions).unwrap();
    db.prune(&cjin_store::Prune { versions: vec![("cargo".into(), versions.to_vec())], ..support::prune() }).unwrap();
    for kept in [&id, &unheld] {
        assert_eq!(db.output_for(kept).unwrap().as_deref(), Some(""));
        assert_eq!(db.observation_of(kept).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
    }
}
