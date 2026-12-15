// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_receipt::{HeldTest, Receipt};
use cjin_store::{Observations, Receipts, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both, run};

fn proof(result: &str, code: &str) -> Receipt {
    Receipt::new(
        "repo".into(), "zut".into(), code.into(),
        [("a.rs".to_string(), code.to_string())].into(), [("/data/x".to_string(), "9".to_string())].into(),
        vec![HeldTest { test: "a".into(), result: result.into(), outcome: "pass".into() }],
        vec![("child".into(), "pass".into())],
    ).unwrap()
}

#[test]
fn receipts_keep_the_newest_exact_match_with_their_file_and_outside_hashes() {
    both(|db| {
        assert_eq!(db.receipt("missing").unwrap(), None);
        assert_eq!(db.latest_receipt("repo", "zut").unwrap(), None);
        let first = proof("one", "hash");
        let id = db.save_receipt(&first).unwrap();
        assert_eq!(id, first.id());
        assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap().as_ref(), Some(&first));
        for (node, level, code) in [("zone", "zut", "hash"), ("repo", "zit", "hash"), ("repo", "zut", "old")] {
            assert_eq!(db.receipt_for(node, level, code).unwrap(), None);
        }
        let newest = proof("two", "hash");
        let next = db.save_receipt(&newest).unwrap();
        assert_ne!(next, id);
        assert_eq!(db.save_receipt(&first).unwrap(), id);
        assert_eq!(db.receipt(&id).unwrap(), Some(first));
        assert_eq!(db.receipt(&next).unwrap().as_ref(), Some(&newest));
        assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap().as_ref(), Some(&newest));
        let other = proof("three", "other");
        db.save_receipt(&other).unwrap();
        let latest = db.latest_receipt("repo", "zut").unwrap().unwrap();
        assert_eq!(latest, other);
        assert_eq!(latest.files["a.rs"], "other");
        assert_eq!(latest.outside["/data/x"], "9");
        assert_eq!(db.latest_receipt("repo", "zit").unwrap(), None);
    });
}

#[test]
fn history_is_scoped_to_named_tests() {
    both(|db| {
        let rows = [cjin_rows::Row::new("wt", "file", "hash")];
        db.save_runs(&[
            run("key", "pass", &rows),
            SavedRun { test: "b", ..run("other", "fail", &[]) },
            SavedRun { test: "c", ..run("key", "pass", &[]) },
        ]).unwrap();
        let tests = ["a".into(), "b".into(), "missing".into()];
        let observed = db.observations_of(&tests).unwrap();
        assert_eq!(observed.len(), 2);
        assert_eq!(observed[&("a".into(), "key".into())][0].outcome, "pass");
        assert_eq!(observed[&("b".into(), "other".into())][0].outcome, "fail");
        let regs = db.registrations_of(&tests).unwrap();
        assert_eq!(regs.by_test.len(), 2);
        assert_eq!(regs.by_test["a"]["key"], rows);
        assert!(regs.by_test["b"]["other"].is_empty());
        assert_eq!(regs.duration_ms, [("a".into(), 42), ("b".into(), 42)].into());
        assert_eq!(regs.latest_key, [("a".into(), "key".into()), ("b".into(), "other".into())].into());
        assert!(db.observations_of(&[]).unwrap().is_empty());
        assert!(db.registrations_of(&[]).unwrap().by_test.is_empty());
    });
}

#[test]
fn version_two_changes_only_on_a_writing_open() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let result = db.save_run(&run("key", "pass", &[])).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("DROP TABLE receipts;
        CREATE TABLE claims(kind TEXT PRIMARY KEY, pid INTEGER, time INTEGER);
        CREATE TABLE recordings(platform TEXT PRIMARY KEY, tests INTEGER, completed INTEGER);
        CREATE TABLE imports(test TEXT, key TEXT, edges TEXT, PRIMARY KEY(test, key));
        UPDATE _storagekit_migrations SET version=2 WHERE kit_id='ccjin';").unwrap();
    let count = |query| sql.query_row::<i64, _, _>(query, [], |row| row.get(0)).unwrap();
    let version = "SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'";
    let obsolete = "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('claims','recordings','imports')";
    let receipt = proof(&result, "hash");
    for mode in [ReadOnly, Write] {
        let db = open_store(dir.path(), "proof", mode).unwrap();
        assert_eq!(db.observations_of(&["a".into()]).unwrap()[&("a".into(), "key".into())][0].id, result);
        assert_eq!(db.receipt(&receipt.id()).unwrap(), None);
        assert_eq!(db.receipt_for("repo", "zut", "hash").unwrap(), None);
        if mode == ReadOnly {
            assert_eq!(count(version), 2);
            assert_eq!(count(obsolete), 3);
            assert_eq!(count("SELECT count(*) FROM sqlite_master WHERE name='receipts'"), 0);
        } else {
            assert_eq!(count(version), 4);
            assert_eq!(count(obsolete), 0);
            db.save_receipt(&receipt).unwrap();
            db.save_receipt(&receipt).unwrap();
            assert_eq!(count("SELECT count(*) FROM receipts"), 1);
        }
    }
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert_eq!(reader.receipt(&receipt.id()).unwrap(), Some(receipt));
}
