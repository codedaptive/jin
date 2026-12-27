// codechi:test zit
#[path = "support/deadline_tests.rs"]
mod deadline_tests;
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, WT};
use cjin_store::*;
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both, run};

#[test]
fn pruning_removes_unlinked_sets_and_members_including_replaced_sets() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_run(&run("k1", "pass", &[Row::new(WT, "x", "x")])).unwrap();
    db.save_run(&run("k1", "pass", &[Row::new(WT, "y", "y")])).unwrap();
    for key in ["k2", "k3", "k4", "k5", "k6", "k7"] {
        db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
    }
    db.prune(&support::prune()).unwrap();
    assert_no_unlinked_sets(dir.path());
}

#[test]
fn an_earlier_form_inventory_row_reads_as_missing_and_is_listed_again() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let rows = [Row::new(WT, "file", "v")];
    for key in ["key", "other"] {
        db.save_inventory_needing("src", key, &rows, &["a".into()], &["skip".into()], None).unwrap();
    }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE inventory SET tests='[[\"a\"],[\"skip\"]]' WHERE source=?1 AND key=?2", ["src", "key"]).unwrap(), 1);
    let inventories = db.inventories_of("src");
    assert!(inventories.is_ok());
    let inventories = inventories.unwrap();
    assert_eq!(inventories.iter().map(|inventory| inventory.key.as_str()).collect::<Vec<_>>(), ["other"]);
    db.save_inventory_needing("src", "key", &rows, &["b".into()], &[], None).unwrap();
    let inventories = db.inventories_of("src").unwrap();
    assert_eq!(inventories.iter().map(|inventory| inventory.key.as_str()).collect::<Vec<_>>(), ["key", "other"]);
    assert_eq!(inventories[0].tests, ["b"]);
    assert_eq!(inventories[0].rows, rows);
}

#[test]
fn a_tests_column_in_an_unknown_shape_reads_as_missing() {
    for value in ["{\"a\":1}", "[[\"a\"]]", "[[\"a\"],[],[\"x\"]]", "[[\"a\"],[],{},1]", "not json"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let rows = [Row::new(WT, "file", "v")];
        for key in ["key", "other"] {
            db.save_inventory_needing("src", key, &rows, &["a".into()], &[], None).unwrap();
        }
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute("UPDATE inventory SET tests=?1 WHERE source=?2 AND key=?3", [value, "src", "key"]).unwrap(), 1);
        let inventories = db.inventories_of("src");
        assert!(inventories.is_ok(), "{value}");
        let inventories = inventories.unwrap();
        assert_eq!(inventories.iter().map(|inventory| inventory.key.as_str()).collect::<Vec<_>>(), ["other"], "{value}");
        db.save_inventory_needing("src", "key", &rows, &["b".into()], &[], None).unwrap();
        let inventories = db.inventories_of("src").unwrap();
        assert_eq!(inventories.iter().map(|inventory| (inventory.key.as_str(), inventory.tests.clone())).collect::<Vec<_>>(),
            [("key", vec!["b".to_string()]), ("other", vec!["a".to_string()])], "{value}");
    }
}

#[test]
fn replacing_an_inventory_removes_its_unlinked_set_and_members() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_inventory_needing("py", "listing", &[Row::new(WT, "data", "old")], &[], &[], None).unwrap();
    let rows = [Row::new(WT, "data", "new")];
    db.save_inventory_needing("py", "listing", &rows, &[], &[], None).unwrap();
    assert_eq!(db.inventories_of("py").unwrap()[0].rows, rows);
    assert_no_unlinked_sets(dir.path());
}

fn assert_no_unlinked_sets(dir: &std::path::Path) {
    let sql = Connection::open(store_path(dir, "proof")).unwrap();
    let count = |query| sql.query_row::<i64, _, _>(query, [], |row| row.get(0)).unwrap();
    assert!(count("SELECT count(*) FROM input_sets") > 0);
    assert_eq!(count("SELECT count(*) FROM input_sets WHERE digest NOT IN (SELECT digest FROM input_links)"), 0);
    assert_eq!(count("SELECT count(*) FROM input_members WHERE digest NOT IN (SELECT digest FROM input_links)"), 0);
}

#[test]
fn overlapping_sets_keep_their_own_readers_and_outputs() {
    both(|db| {
        let common = Row::new(WT, "base", "same");
        let first = [common.clone(), Row::new(WT, "module", "one")];
        let second = [common, Row::new(WT, "module", "two")];
        let mut other = run("b", "fail", &second);
        other.test = "other";
        other.output = "broken";
        let ids = db.save_runs(&[run("a", "pass", &first), other]).unwrap();
        assert_eq!(ids.len(), 2);
        assert_eq!(db.output_for(&ids[0]).unwrap().unwrap(), "log");
        assert_eq!(db.output_for(&ids[1]).unwrap().unwrap(), "broken");
        let readers = [("a".to_string(), "a".to_string())].into();
        assert_eq!(db.tests_for_paths("module", Some("one")).unwrap(), readers);
        assert_eq!(db.tests_for_paths("base", None).unwrap().len(), 2);
        assert_eq!(db.rows_of("other", "b").unwrap(), second);
    });
}

#[test]
fn a_large_repeated_set_is_stored_once_across_batches_and_discovery() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let rows: Vec<_> = (0..2000).map(|i| Row::new(WT, format!("modules/{i}"), "abc")).collect();
    db.save_inventory_needing("py", "listing", &rows, &[], &[], None).unwrap();
    let mut reversed = rows.clone();
    reversed.reverse();
    for batch in 0..2 {
        let names: Vec<_> = (0..60).map(|i| format!("test-{batch}-{i}")).collect();
        let runs: Vec<_> = names.iter().map(|test| SavedRun { test, ..run("key", "pass", &reversed) }).collect();
        db.save_runs(&runs).unwrap();
    }
    drop(db);
    let path = store_path(dir.path(), "proof");
    assert!(path.metadata().unwrap().len() < 2_000_000);
    let sql = Connection::open(&path).unwrap();
    let count: i64 = sql.query_row("SELECT count(*) FROM input_sets", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 1);
    let reader = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    assert_eq!(reader.rows_of("test-1-59", "key").unwrap(), rows);
    assert_eq!(reader.tests_for_paths("modules/1999", None).unwrap().len(), 120);
}

#[test]
fn damaged_output_is_missing_without_marking_the_store() {
    for (damage, reason) in [
        ("DELETE FROM outputs WHERE id=?1", "its output cannot be read"),
        ("UPDATE outputs SET text=X'00ff' WHERE id=?1", "its output cannot be decoded"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let mut older = run("k", "error", &[]);
        older.output = "older failure";
        let older_id = db.save_run(&older).unwrap();
        let mut newest = run("k", "error", &[]);
        newest.output = "newest failure";
        let damaged_id = db.save_run(&newest).unwrap();
        let mut unrelated = run("other", "error", &[]);
        unrelated.output = "unrelated failure";
        let unrelated_id = db.save_run(&unrelated).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute("UPDATE observations SET time=1 WHERE id=?1", [&older_id]).unwrap();
        sql.execute("UPDATE observations SET time=2 WHERE id=?1", [&damaged_id]).unwrap();
        assert_eq!(sql.execute(damage, [&damaged_id]).unwrap(), 1, "{damage}");
        let error = db.output_for(&damaged_id).unwrap_err();
        assert_eq!(error, reason, "{damage}");
        assert!(Unusable::of(&error).is_none(), "{damage}");
        let observations = db.observations_of(&["a".into()]).unwrap();
        let records = &observations[&("a".into(), "k".into())];
        assert!(matches!(records.as_slice(), [Recorded::Read(older), Recorded::Damaged(damaged)]
            if older.id == older_id && damaged.id == damaged_id && damaged.reason == reason), "{damage}: {records:?}");
        assert_eq!(db.output_for(&unrelated_id), Ok(Some("unrelated failure".into())), "{damage}");
        assert_eq!(db.output_for("unknown"), Ok(None), "{damage}");
    }
}

#[test]
fn counted_orders_damaged_output_by_record_time() {
    both(|db| {
        let ids = db.save_runs(&[run("k", "fail", &[]), run("k", "fail", &[])]).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let record = |id: &str| observations[&("a".into(), "k".into())].iter().find_map(|record| match record {
            Recorded::Read(row) if row.id == id => Some(row.clone()),
            _ => None,
        }).unwrap();
        let mut kept = record(&ids[0]);
        let mut damaged = record(&ids[1]);
        kept.time = RecordTime::At(14);
        damaged.time = RecordTime::At(14);
        let mut newer = kept.clone();
        newer.time = RecordTime::At(15);
        for (case, seen, expected) in [
            ("newer kept", vec![&damaged, &newer], Counted::Kept { kept: vec![&newer], unread: vec![(ids[1].clone(), "its output cannot be read".into())] }),
            ("kept then damaged", vec![&kept, &damaged], Counted::Missing(vec![(ids[1].clone(), "its output cannot be read".into())])),
            ("damaged then kept", vec![&damaged, &kept], Counted::Missing(vec![(ids[1].clone(), "its output cannot be read".into())])),
        ] {
            assert_eq!(counted("a", seen, |id| {
                if id == ids[1] { Err("its output cannot be read".into()) } else { db.output_for(id) }
            }), Ok(expected), "{case}");
        }
    });
}

#[test]
fn observation_of_reports_damaged_pass_output() {
    for (damage, reason) in [
        ("DELETE FROM outputs WHERE id=?1", "its output cannot be read"),
        ("UPDATE outputs SET text=X'00ff' WHERE id=?1", "its output cannot be decoded"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let id = db.save_run(&run("k", "pass", &[])).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute(damage, [&id]).unwrap(), 1, "{damage}");
        assert_eq!(db.observation_of(&id).unwrap().unwrap().outcome, StoredOutcome::Damaged(reason.into()), "{damage}");
    }
}

#[test]
fn an_unknown_outcome_reads_as_damaged_on_both_paths() {
    both(|db| {
        let id = db.save_run(&run("k", "bogus", &[])).unwrap();
        let observation = db.observation_of(&id).unwrap().unwrap();
        assert_eq!(observation.outcome, StoredOutcome::Damaged("unknown outcome".into()), "observation_of");
        let observations = db.observations_of(&["a".into()]).unwrap();
        let records = &observations[&("a".into(), "k".into())];
        assert!(matches!(records.as_slice(), [Recorded::Damaged(d)] if d.id == id && d.reason == "unknown outcome"),
            "observations_of: {records:?}");
    });
}

#[test]
fn a_late_output_error_rolls_back_the_entire_batch() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse BEFORE INSERT ON outputs WHEN NEW.text='reject'
        BEGIN SELECT RAISE(ABORT, 'rejected output'); END;").unwrap();
    let rows = [Row::new(WT, "input", "one")];
    let rejected = SavedRun { output: "reject", ..run("second", "fail", &rows) };
    assert!(db.save_runs(&[run("first", "pass", &rows), rejected]).unwrap_err().contains("rejected output"));
    assert!(Unusable::of(&db.observations_of(&["a".into()]).unwrap_err()).is_some());
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    assert!(db.observations_of(&["a".into()]).unwrap().is_empty());
    assert!(db.registrations_of(&["a".into()]).unwrap().by_test.is_empty());
    assert!(db.tests_for_paths("input", None).unwrap().is_empty());
    db.save_run(&run("retry", "pass", &rows)).unwrap();
    assert_eq!(db.rows_of("a", "retry").unwrap(), rows);
}


#[test]
fn a_missing_or_invalid_input_set_cannot_supply_a_match() {
    for damage in ["UPDATE input_sets SET members='[]'", "DELETE FROM input_sets", "DELETE FROM input_rows"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let rows = [Row::new(WT, "data", "old")];
        db.save_run(&SavedRun { group: Some(("g", "v", &rows)), ..run("k", "pass", &rows) }).unwrap();
        db.save_inventory_needing("py", "listing", &rows, &[], &[], None).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute_batch(damage).unwrap();
        assert!(db.rows_of("a", "k").unwrap().is_empty(), "{damage}");
        assert!(db.registrations_of(&["a".into()]).unwrap().by_test.is_empty(), "{damage}");
        assert!(db.groups_of(&[("g".into(), "v".into())]).unwrap().is_empty(), "{damage}");
        assert!(db.inventories_of("py").unwrap().is_empty(), "{damage}");
    }
}


#[test]
fn oversized_store_is_pruned_only_on_request_and_remains_usable() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    for key in ["k1", "k2", "k3", "k4", "k5"] {
        db.save_run(&run(key, "pass", &[])).unwrap();
    }
    drop(db);

    let path = store_path(dir.path(), "proof");
    let sql = Connection::open(&path).unwrap();
    for (id, key, time) in [("o1", "old1", 1), ("o2", "old2", 2)] {
        sql.execute("INSERT INTO registrations VALUES ('a', ?1, 42, 'p', ?2)", (key, time)).unwrap();
        sql.execute("INSERT INTO observations (id, test, key, outcome, forgotten, time, caller, versions, serial) VALUES (?1, 'a', ?2, 'pass', 0, ?3, 'c', 0, ?3+5)", (id, key, time)).unwrap();
        sql.execute("INSERT INTO outputs (id, text, serial) VALUES (?1, 'old output', ?2+5)", (id, time)).unwrap();
    }
    for sequence in 1..=6 {
        let id = format!("r{sequence}");
        let code = format!("c{sequence}");
        sql.execute("INSERT INTO receipts VALUES (?1, 'n', 'zut', ?2, 'pass', '[]', '[]', 1)", (&id, &code)).unwrap();
        sql.execute("INSERT INTO receipt_states VALUES (?1, 'n', 'zut', '{}', '{}', ?2, 0)", (&id, sequence)).unwrap();
    }
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    assert!(db.output_for("o1").unwrap().is_some());
    assert!(db.receipt_for("n", "zut", "c1").unwrap().is_some());
    assert!(!path.with_extension("bound").exists());
    for _ in 0..10 {
        db.prune(&support::prune()).unwrap();
    }
    assert!(!path.with_extension("bound").exists());
    let observations = db.observations_of(&["a".into()]).unwrap();
    for key in ["old1", "old2"] {
        assert!(!observations.contains_key(&("a".into(), key.into())));
    }
    assert!(db.output_for("o1").unwrap().is_none());
    for key in ["k1", "k2", "k3"] {
        assert!(!observations.contains_key(&("a".into(), key.into())));
    }
    for key in ["k4", "k5"] {
        assert!(observations.contains_key(&("a".into(), key.into())));
    }
    for code in ["c1", "c2", "c3", "c4"] {
        assert!(db.receipt_for("n", "zut", code).unwrap().is_none());
    }
    for code in ["c5", "c6"] {
        assert!(db.receipt_for("n", "zut", code).unwrap().is_some());
    }
}

#[test]
fn registrations_of_tests_saved_apart_and_sharing_rows_keep_each_its_own_rows() {
    both(|db| {
        let first = [Row::new(WT, "base", "same"), Row::new(WT, "module", "one")];
        let second = [Row::new(WT, "base", "same"), Row::new(WT, "module", "two"), Row::new(WT, "extra", "x")];
        db.save_run(&run("k1", "pass", &first)).unwrap();
        db.save_run(&SavedRun { test: "b", ..run("k2", "pass", &second) }).unwrap();
        db.save_run(&SavedRun { test: "c", ..run("k3", "pass", &first) }).unwrap();
        let regs = db.registrations_of(&["a".into(), "b".into(), "c".into()]).unwrap();
        assert_eq!(*regs.by_test["a"]["k1"], first);
        assert_eq!(*regs.by_test["b"]["k2"], second);
        assert_eq!(*regs.by_test["c"]["k3"], first);
        let readers: std::collections::BTreeSet<_> = [("b".to_string(), "k2".to_string())].into();
        assert_eq!(db.tests_for_paths("extra", Some("x")).unwrap(), readers);
        assert_eq!(db.tests_for_paths("base", None).unwrap().len(), 3);
    });
}
