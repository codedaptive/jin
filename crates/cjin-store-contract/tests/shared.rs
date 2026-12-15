//! Shared inputs, atomic publication and upgrades of recorded databases.
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, WT};
use cjin_store::*;
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both, run};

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
        let seen = std::cell::Cell::new(0);
        let changed = db.changed_registrations(&|row| {
            seen.set(seen.get() + 1);
            if row.name == "base" { row.hash.clone() } else { "two".into() }
        }).unwrap();
        assert_eq!(seen.get(), 3);
        assert_eq!(changed, [("a".into(), "a".into())].into());
        assert_eq!(db.tests_for_paths("module", Some("one")).unwrap(), changed);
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
fn a_late_output_error_rolls_back_the_entire_batch() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse BEFORE INSERT ON outputs WHEN NEW.text='reject'
        BEGIN SELECT RAISE(ABORT, 'rejected output'); END;").unwrap();
    let rows = [Row::new(WT, "input", "one")];
    let rejected = SavedRun { output: "reject", ..run("second", "fail", &rows) };
    assert!(db.save_runs(&[run("first", "pass", &rows), rejected]).unwrap_err().contains("rejected output"));
    assert!(db.all_observations().unwrap().is_empty());
    assert!(db.registrations_index().unwrap().is_empty());
    assert!(db.tests_for_paths("input", None).unwrap().is_empty());
    db.save_run(&run("retry", "pass", &rows)).unwrap();
    assert_eq!(db.rows_of("a", "retry").unwrap(), rows);
}

#[test]
fn a_recorded_version_one_store_keeps_results_and_reverse_lookups_after_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let old = open_store(dir.path(), "proof", Write).unwrap();
    old.set_recorded("p", 1).unwrap();
    drop(old);
    // Give the fixture the exact physical rows and schema ledger used by 2.0.5 and 2.0.6.
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("DROP TABLE input_links; DROP TABLE input_sets; DROP TABLE input_blocks;
        UPDATE _storagekit_migrations SET version=1 WHERE kit_id='ccjin';
        INSERT INTO registrations VALUES ('a','old',42,'p',123);
        INSERT INTO registration_rows VALUES ('a','old','wt','module','one');
        INSERT INTO paths VALUES ('wt','module','one','a','old');
        INSERT INTO row_hashes VALUES ('wt','module','one');
        INSERT INTO observations VALUES ('result','a','old','pass',0,123,'cjin');
        INSERT INTO outputs VALUES ('result','original');
        INSERT INTO inventory VALUES ('py','listing','[[\"a\"],[]]',123);
        INSERT INTO inventory_rows VALUES ('py','listing','wt','module','one');").unwrap();
    drop(sql);
    let rows = [Row::new(WT, "module", "one")];
    for mode in [ReadOnly, Write, ReadOnly] {
        let db = open_store(dir.path(), "proof", mode).unwrap();
        assert!(db.is_recorded("p").unwrap());
        assert_eq!(db.inventories_of("py").unwrap()[0].rows, rows);
        assert_eq!(db.rows_of("a", "old").unwrap(), rows);
        assert_eq!(db.all_observations().unwrap()[&("a".into(), "old".into())][0].id, "result");
        assert_eq!(db.output_for("result").unwrap().unwrap(), "original");
        if mode == Write {
            db.save_run(&run("new", "pass", &[Row::new(WT, "module", "two")])).unwrap();
        }
        let changed = db.changed_registrations(&|_| "two".into()).unwrap();
        assert_eq!(changed, [("a".into(), "old".into())].into());
        assert_eq!(db.tests_for_paths("module", Some("one")).unwrap(), changed);
    }
}

#[test]
fn a_missing_or_invalid_input_set_cannot_supply_a_match() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    db.save_run(&run("k", "pass", &[Row::new(WT, "data", "old")])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for damage in ["UPDATE input_sets SET members='[]'", "DELETE FROM input_sets"] {
        sql.execute_batch(damage).unwrap();
        assert!(db.changed_registrations(&|r| r.hash.clone()).is_err());
        assert!(db.rows_of("a", "k").is_err());
    }
}
