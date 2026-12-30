// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, WT};
use cjin_store::{History, Newest, Observations, Paths, Receipt, Receipts, RegistrationIndex, SavedRun, Unread, UnreadKind};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::collections::{BTreeSet, HashMap};
use support::run;

#[test]
fn damage_to_a_shared_input_makes_every_record_reading_it_missing_in_database() {
    let mut failed = Vec::new();
    for (case, new_rows, shared_set) in [
        ("shared row", vec![Row::new(WT, "f", "f"), Row::new(WT, "g", "g")], false),
        ("shared set", vec![Row::new(WT, "f", "f")], true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            db.save_run(&run("old", "pass", &[Row::new(WT, "f", "f")]), &[]).unwrap();
            db.save_run(&run("new", "pass", &new_rows), &[]).unwrap();
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            if shared_set {
                assert!(sql.query_row("SELECT (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='old') = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')", [], |row| row.get::<_, bool>(0)).unwrap(), "{case}: shared digest");
                assert_eq!(sql.execute("DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')", []).unwrap(), 1, "{case}: delete shared set");
            } else {
                let count: i64 = sql.query_row("SELECT count(*) FROM input_rows WHERE name='f'", [], |row| row.get(0)).unwrap();
                assert_eq!(count, 1, "{case}: shared row count");
                assert_eq!(sql.execute("DELETE FROM input_rows WHERE name='f'", []).unwrap(), 1, "{case}: delete shared row");
            }
            drop(sql);
            let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
            let expected = HashMap::from([("a".into(), Newest::Unusable("new".into()))]);
            assert_eq!(db.latest_keys(&["a".into()]).unwrap(), expected, "{case}: latest keys");
            let registrations = db.registrations_of(&["a".into()]).unwrap();
            assert_eq!(registrations.latest_key, expected, "{case}: registrations latest key");
            assert!(!registrations.by_test.contains_key("a"), "{case}: usable records");
            assert_eq!(db.unsettled_among(&["".into()]).unwrap(), BTreeSet::from(["a".to_string()]), "{case}: unsettled");
        });
        if result.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn failing_run_does_not_remove_a_receipt_named_by_an_unreadable_link() {
    let mut failed = Vec::new();
    for (case, link) in [
        ("test link", "INSERT INTO receipt_tests (test, receipt) VALUES ('a', X'ff')"),
        ("parent link", "INSERT INTO receipt_children (child, receipt) VALUES ('child', X'ff')"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let receipt = Receipt::new("other".into(), "zut".into(), "keep".into(), Default::default(), Default::default(), vec![], vec![]).unwrap();
            let id = db.save_receipt(&receipt).unwrap();
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute("UPDATE receipts SET id='' WHERE id=?1", [&id]).unwrap(), 1);
            if case == "parent link" {
                sql.execute("INSERT INTO receipt_tests (test, receipt) VALUES ('a', 'child')", []).unwrap();
            }
            sql.execute(link, []).unwrap();
            db.save_run(&run("failing", "fail", &[]), &[]).unwrap();
            let remaining: i64 = sql.query_row("SELECT count(*) FROM receipts WHERE id='' AND node='other'", [], |r| r.get(0)).unwrap();
            assert_eq!(remaining, 1, "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn pruning_does_not_remove_a_receipt_named_by_an_unreadable_id() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let make = |node: &str, code: &str| Receipt::new(node.into(), "zut".into(), code.into(), Default::default(), Default::default(), vec![], vec![]).unwrap();
    let keep = db.save_receipt(&make("other", "keep")).unwrap();
    let damaged = db.save_receipt(&make("scope", "old")).unwrap();
    for code in ["new1", "new2"] { db.save_receipt(&make("scope", code)).unwrap(); }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE receipts SET id='' WHERE id=?1", [&keep]).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE receipts SET id=X'ff' WHERE id=?1", [&damaged]).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE receipt_states SET id='' WHERE id=?1", [&damaged]).unwrap(), 1);
    db.prune_all(&support::prune()).unwrap();
    let remaining: i64 = sql.query_row("SELECT count(*) FROM receipts WHERE id='' AND node='other'", [], |r| r.get(0)).unwrap();
    assert_eq!(remaining, 1);
    assert_eq!(sql.query_row("SELECT count(*) FROM receipts WHERE id=X'ff'", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    assert_eq!(db.unread_calls(), vec![Unread {
        kind: UnreadKind::Receipt, name: "scope zut old".into(), reason: "its id cannot be read".into(),
    }]);
}

#[test]
fn pruning_names_each_unlinked_damaged_receipt_and_removes_it() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    for code in ["first", "second"] {
        let receipt = Receipt::new("scope".into(), "zut".into(), code.into(), Default::default(), Default::default(), vec![], vec![]).unwrap();
        db.save_receipt(&receipt).unwrap();
    }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE receipts SET code='same', tests=X'ff' WHERE node='scope'", []).unwrap(), 2);
    db.prune_all(&support::prune()).unwrap();
    assert_eq!(sql.query_row("SELECT count(*) FROM receipts WHERE node='scope'", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    let expected = Unread { kind: UnreadKind::Receipt, name: "scope zut same".into(), reason: "its tests cannot be read".into() };
    assert_eq!(db.unread_calls(), vec![expected.clone(), expected]);
}

#[test]
fn registration_reads_name_a_shared_damaged_row_under_the_first_test() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let rows = [Row::new(WT, "shared", "hash")];
    db.save_runs(&[
        SavedRun { test: "z", ..run("key", "pass", &rows) },
        SavedRun { test: "a", ..run("key", "pass", &rows) },
    ], &[]).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE input_rows SET hash=X'ff' WHERE name='shared'", []).unwrap(), 1);
    drop(sql);
    for tests in [["z", "a"], ["a", "z"]] {
        let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
        let tests = tests.map(str::to_string);
        let registrations = db.registrations_of(&tests).unwrap();
        assert_eq!(registrations.latest_key.get("a"), Some(&Newest::Unusable("key".into())));
        assert_eq!(registrations.latest_key.get("z"), Some(&Newest::Unusable("key".into())));
        assert_eq!(db.unread_calls(), vec![Unread {
            kind: UnreadKind::InputRecord, name: "a".into(), reason: "its hash cannot be read".into(),
        }], "{tests:?}");
    }
}

#[test]
fn readers_name_an_unreadable_input_set_digest() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_run(&run("key", "pass", &[Row::new(WT, "file", "hash")]), &[]).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE input_sets SET digest=X'ff'", []).unwrap(), 1);
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    db.readers(WT, "file").unwrap();
    assert_eq!(db.unread_calls(), vec![Unread {
        kind: UnreadKind::InputRecord, name: "a".into(), reason: "its digest cannot be read".into(),
    }]);
}
