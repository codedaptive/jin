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
    let db = open_store(dir.path(), "proof", Write).unwrap();
    db.save_run(&run("k1", "pass", &[Row::new(WT, "x", "x")])).unwrap();
    db.save_run(&run("k1", "pass", &[Row::new(WT, "y", "y")])).unwrap();
    for key in ["k2", "k3", "k4", "k5", "k6", "k7"] {
        db.save_run(&run(key, "pass", &[Row::new(WT, key, key)])).unwrap();
    }
    db.prune(&support::prune()).unwrap();
    assert_no_unlinked_sets(dir.path());
}

#[test]
fn inventory_keeps_its_needs_features_map() {
    both(|db| {
        let cases = [
            ("map", Some([("kit::seams".into(), "kit/tests".into()), ("app::slow".into(), "app/tests/slow".into())].into()),
                Some([("kit::seams".into(), "kit/tests".into()), ("app::slow".into(), "app/tests/slow".into())].into()), false),
            ("empty", Some(std::collections::BTreeMap::new()), Some(std::collections::BTreeMap::new()), false),
            ("none", None, None, false),
            ("plain", None, None, true),
        ];
        for (key, input, expected, plain) in cases {
            if plain {
                db.save_inventory("src", key, &[Row::new(WT, "file", key)], &["a".into()], &["skip".into()]).unwrap();
            } else {
                db.save_inventory_needing("src", key, &[Row::new(WT, "file", key)], &["a".into()], &["skip".into()], input.as_ref()).unwrap();
            }
            let inventories = db.inventories_of("src").unwrap();
            let inventory = inventories.iter().find(|inventory| inventory.key == key).unwrap();
            assert_eq!(inventory.needs_features, expected, "{key}");
            if key == "map" {
                assert_eq!(inventory.tests, ["a"], "{key}");
                assert_eq!(inventory.ignored, ["skip"], "{key}");
            }
        }
    });
}

#[test]
fn replacing_an_inventory_removes_its_unlinked_set_and_members() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    db.save_inventory("py", "listing", &[Row::new(WT, "data", "old")], &[], &[]).unwrap();
    let rows = [Row::new(WT, "data", "new")];
    db.save_inventory("py", "listing", &rows, &[], &[]).unwrap();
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
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let rows: Vec<_> = (0..2000).map(|i| Row::new(WT, format!("modules/{i}"), "abc")).collect();
    db.save_inventory("py", "listing", &rows, &[], &[]).unwrap();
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
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert_eq!(reader.rows_of("test-1-59", "key").unwrap(), rows);
    assert_eq!(reader.tests_for_paths("modules/1999", None).unwrap().len(), 120);
}

#[test]
fn damaged_output_is_missing_without_marking_the_store() {
    for damage in [
        "DELETE FROM outputs WHERE id=?1",
        "UPDATE outputs SET text=X'00ff' WHERE id=?1",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", Write).unwrap();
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
        let result = db.output_for(&damaged_id);
        assert!(result.is_err(), "{damage}: {result:?}");
        assert!(Unusable::of(&result.unwrap_err()).is_none(), "{damage}");
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(
            counted(observations[&("a".into(), "k".into())].iter(), |id| db.output_for(id)),
            Ok(Counted::Missing(damaged_id)),
            "{damage}",
        );
        assert_eq!(db.output_for(&unrelated_id), Ok(Some("unrelated failure".into())), "{damage}");
        assert_eq!(db.output_for("unknown"), Ok(None), "{damage}");
    }
}

#[test]
fn a_late_output_error_rolls_back_the_entire_batch() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse BEFORE INSERT ON outputs WHEN NEW.text='reject'
        BEGIN SELECT RAISE(ABORT, 'rejected output'); END;").unwrap();
    let rows = [Row::new(WT, "input", "one")];
    let rejected = SavedRun { output: "reject", ..run("second", "fail", &rows) };
    assert!(db.save_runs(&[run("first", "pass", &rows), rejected]).unwrap_err().contains("rejected output"));
    assert!(Unusable::of(&db.observations_of(&["a".into()]).unwrap_err()).is_some());
    let db = open_store(dir.path(), "proof", Write).unwrap();
    assert!(db.observations_of(&["a".into()]).unwrap().is_empty());
    assert!(db.registrations_of(&["a".into()]).unwrap().by_test.is_empty());
    assert!(db.tests_for_paths("input", None).unwrap().is_empty());
    db.save_run(&run("retry", "pass", &rows)).unwrap();
    assert_eq!(db.rows_of("a", "retry").unwrap(), rows);
}

#[test]
fn a_recorded_version_one_store_keeps_results_and_reverse_lookups_after_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", Write).unwrap());
    // Give the fixture the exact physical rows and schema ledger used by 2.0.5 and 2.0.6.
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("DROP TABLE input_links; DROP TABLE input_sets; DROP TABLE input_blocks;
        UPDATE _storagekit_migrations SET version=1 WHERE kit_id='ccjin';
        INSERT INTO registrations VALUES ('a','old',42,'p',123);
        INSERT INTO registration_rows VALUES ('a','old','wt','module','one');
        INSERT INTO paths VALUES ('wt','module','one','a','old');
        INSERT INTO row_hashes VALUES ('wt','module','one');
        INSERT INTO observations VALUES ('result','a','old','pass',0,123,'cjin',0);
        INSERT INTO outputs VALUES ('result','original');
        INSERT INTO inventory VALUES ('py','listing','[[\"a\"],[]]',123);
        INSERT INTO inventory_rows VALUES ('py','listing','wt','module','one');").unwrap();
    drop(sql);
    let rows = [Row::new(WT, "module", "one")];
    for mode in [ReadOnly, Write, ReadOnly] {
        let db = open_store(dir.path(), "proof", mode).unwrap();
        assert_eq!(db.inventories_of("py").unwrap()[0].rows, rows);
        assert_eq!(db.inventories_of("py").unwrap()[0].needs_features, None);
        assert_eq!(db.rows_of("a", "old").unwrap(), rows);
        assert_eq!(db.observations_of(&["a".into()]).unwrap()[&("a".into(), "old".into())][0].id, "result");
        assert_eq!(db.output_for("result").unwrap().unwrap(), "original");
        if mode == Write {
            db.save_run(&run("new", "pass", &[Row::new(WT, "module", "two")])).unwrap();
        }
        let readers = [("a".to_string(), "old".to_string())].into();
        assert_eq!(db.tests_for_paths("module", Some("one")).unwrap(), readers);
    }
}

#[test]
fn a_missing_or_invalid_input_set_cannot_supply_a_match() {
    for damage in ["UPDATE input_sets SET members='[]'", "DELETE FROM input_sets", "DELETE FROM input_rows"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", Write).unwrap();
        let rows = [Row::new(WT, "data", "old")];
        db.save_run(&SavedRun { group: Some(("g", "v", &rows)), ..run("k", "pass", &rows) }).unwrap();
        db.save_inventory("py", "listing", &rows, &[], &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute_batch(damage).unwrap();
        assert!(db.rows_of("a", "k").unwrap().is_empty(), "{damage}");
        assert!(db.registrations_of(&["a".into()]).unwrap().by_test.is_empty(), "{damage}");
        assert!(db.groups_of(&[("g".into(), "v".into())]).unwrap().is_empty(), "{damage}");
        assert!(db.inventories_of("py").unwrap().is_empty(), "{damage}");
    }
}

#[test]
fn a_tests_column_in_neither_shape_fails_the_read() {
    for value in [r#"{"a":1}"#, r#"[["a"]]"#, r#"[["a"],[],["x"]]"#, r#"[["a"],[],{},1]"#, "not json"] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", Write).unwrap();
        let rows = [Row::new(WT, "data", "old")];
        db.save_inventory("py", "listing", &rows, &[], &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        sql.execute("UPDATE inventory SET tests=?1", [value]).unwrap();
        assert!(db.inventories_of("py").is_err(), "{value}");
    }
}

#[test]
fn inputs_kept_in_blocks_are_indexed_on_the_first_writing_open() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let members = [Row::new(WT, "member", "m")];
    let rows = [Row::new(WT, "module", "one"), Row::new(cjin_rows::GROUP, "g", "v")];
    db.save_run(&SavedRun { group: Some(("g", "v", &members)), ..run("k", "pass", &rows) }).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let mut read = sql.prepare("SELECT kind, name, hash FROM input_rows ORDER BY position").unwrap();
    let triples: Vec<[String; 3]> = read.query_map([], |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?])).unwrap().map(Result::unwrap).collect();
    drop(read);
    let block = serde_json::to_string(&triples).unwrap();
    sql.execute("INSERT INTO input_blocks (id, data) VALUES (0, ?1)", [block]).unwrap();
    sql.execute_batch("DELETE FROM input_rows; DELETE FROM input_members;").unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let readers = [("a".to_string(), "k".to_string())].into();
    assert_eq!(db.tests_for_paths("module", Some("one")).unwrap(), readers);
    assert_eq!(db.tests_for_paths("member", None).unwrap(), readers);
    assert_eq!(db.rows_of("a", "k").unwrap(), rows);
    assert_eq!(db.groups_of(&[("g".into(), "v".into())]).unwrap()[&("g".into(), "v".into())], members);
}

#[test]
fn oversized_store_is_pruned_only_on_request_and_remains_usable() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    for key in ["k1", "k2", "k3", "k4", "k5"] {
        db.save_run(&run(key, "pass", &[])).unwrap();
    }
    drop(db);

    let path = store_path(dir.path(), "proof");
    let sql = Connection::open(&path).unwrap();
    for (id, key, time) in [("o1", "old1", 1), ("o2", "old2", 2)] {
        sql.execute("INSERT INTO registrations VALUES ('a', ?1, 42, 'p', ?2)", (key, time)).unwrap();
        sql.execute("INSERT INTO observations VALUES (?1, 'a', ?2, 'pass', 0, ?3, 'c', 0)", (id, key, time)).unwrap();
        sql.execute("INSERT INTO outputs VALUES (?1, 'old output')", [id]).unwrap();
    }
    for sequence in 1..=6 {
        let id = format!("r{sequence}");
        let code = format!("c{sequence}");
        sql.execute("INSERT INTO receipts VALUES (?1, 'n', 'zut', ?2, 'pass', '[]', '[]', 1)", (&id, &code)).unwrap();
        sql.execute("INSERT INTO receipt_states VALUES (?1, 'n', 'zut', '{}', '{}', ?2, 0)", (&id, sequence)).unwrap();
    }
    drop(sql);
    let db = open_store(dir.path(), "proof", Write).unwrap();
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
    for key in ["k1", "k2", "k3", "k4", "k5"] {
        assert!(observations.contains_key(&("a".into(), key.into())));
    }
    assert!(db.receipt_for("n", "zut", "c1").unwrap().is_none());
    assert!(db.receipt_for("n", "zut", "c6").unwrap().is_some());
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
