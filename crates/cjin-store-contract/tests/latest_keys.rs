// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, WT};
use cjin_store::{Observations, RegistrationIndex, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::collections::HashMap;
use support::{both, run};

#[test]
fn latest_keys_returns_only_the_newest_keys_for_requested_tests() {
    both(|db| {
        let rows = [Row::new(WT, "module", "one")];
        db.save_run(&run("old", "pass", &[])).unwrap();
        db.save_runs(&[
            run("new", "pass", &[]),
            SavedRun { test: "b", ..run("with-rows", "pass", &rows) },
            SavedRun { test: "other", ..run("unasked", "pass", &rows) },
        ]).unwrap();
        let tests = ["a".into(), "b".into(), "absent".into()];
        let latest = db.latest_keys(&tests).unwrap();
        assert_eq!(latest, db.registrations_of(&tests).unwrap().latest_key);
        assert_eq!(latest, HashMap::from([("a".into(), "new".into()), ("b".into(), "with-rows".into())]));
        assert!(db.latest_keys(&[]).unwrap().is_empty());
    });
}

#[test]
fn latest_keys_survives_missing_input_sets() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let rows = [Row::new(WT, "module", "one")];
    db.save_run(&run("old", "pass", &rows)).unwrap();
    db.save_run(&run("new", "pass", &rows)).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert!(sql.execute("DELETE FROM input_sets", []).unwrap() > 0);
    drop(sql);
    let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
    let tests = ["a".into()];
    assert_eq!(db.latest_keys(&tests).unwrap(), HashMap::from([("a".into(), "new".into())]));
    let regs = db.registrations_of(&tests).unwrap();
    assert!(regs.by_test.is_empty());
    assert!(regs.latest_key.is_empty());
}

#[test]
fn latest_keys_answers_a_repeated_test_name_with_its_newest_key() {
    both(|db| {
        db.save_run(&run("old", "pass", &[])).unwrap();
        db.save_run(&run("new", "pass", &[])).unwrap();
        let tests = ["a".into(), "a".into()];
        let newest = HashMap::from([("a".into(), "new".into())]);
        assert_eq!(db.latest_keys(&tests).unwrap(), newest);
        assert_eq!(db.registrations_of(&tests).unwrap().latest_key, newest);
    });
}
