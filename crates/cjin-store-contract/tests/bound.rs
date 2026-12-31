// codechi:test zit
mod support;
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, GROUP, WT};
use ccsrv_db::OpenMode;
use cjin_store::{Deadline, History, Holder, Inventories, Live, Observations, Prune, Receipts, RegistrationIndex, SavedRun, StoredOutcome, Unusable, KEPT_CODES};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use store_memory::Memory;
use support::{both, both_kinds, prune, read, run};

fn receipt(node: &str, code: &str, tests: Vec<HeldTest>, children: &[&str]) -> Receipt {
    Receipt::new(
        node.into(), "zut".into(), code.into(), Default::default(), Default::default(), tests,
        children.iter().map(|id| (id.to_string(), "pass".into())).collect(),
    ).unwrap()
}

#[test]
fn prune_keeps_each_roots_listings_on_its_newest_codes() {
    both(|db| {
        for key in ["b-old", "b-new"] {
            db.save_inventory_needing("b", key, &[Row::new(WT, "f.py", key)], &["t".to_string()], &[], None, &[("t".into(), "f.py".into())]).unwrap();
        }
        for i in 0..KEPT_CODES + 2 {
            db.save_inventory_needing("a", &format!("k{i:02}"), &[Row::new(WT, "f.py", format!("h{i}"))], &["t".to_string()], &[], None, &[("t".into(), "f.py".into())]).unwrap();
        }
        db.prune(&prune()).unwrap();
        let mut a: Vec<_> = db.inventories_of("a").unwrap().into_iter().map(|listing| listing.key).collect();
        a.sort();
        assert_eq!(a, (2..KEPT_CODES + 2).map(|i| format!("k{i:02}")).collect::<Vec<_>>());
        let mut b: Vec<_> = db.inventories_of("b").unwrap().into_iter().map(|listing| listing.key).collect();
        b.sort();
        assert_eq!(b, ["b-new", "b-old"]);
    });
}

#[test]
fn a_removed_listing_takes_its_record_of_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    for i in 0..KEPT_CODES + 2 {
        db.save_inventory_needing("a", &format!("k{i:02}"), &[Row::new(WT, "f.py", format!("h{i}"))], &["t".to_string()], &[], None, &[("t".into(), "f.py".into())]).unwrap();
    }
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let kept = format!("k{:02}", KEPT_CODES + 1);
    for key in ["k00", "k01", kept.as_str()] {
        sql.execute("INSERT INTO inventory_rows VALUES (?1,?2,'wt','module','one')", ["a", key]).unwrap();
    }
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    db.prune(&prune()).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let remaining: i64 = sql.query_row("SELECT count(*) FROM input_links WHERE scope='inventory' AND owner='a'", [], |row| row.get(0)).unwrap();
    assert_eq!(remaining, KEPT_CODES as i64);
    let removed: i64 = sql.query_row("SELECT count(*) FROM input_links WHERE scope='inventory' AND owner='a' AND key IN ('k00','k01')", [], |row| row.get(0)).unwrap();
    assert_eq!(removed, 0);
    let removed_rows: i64 = sql.query_row("SELECT count(*) FROM inventory_rows WHERE source='a' AND key IN ('k00','k01')", [], |row| row.get(0)).unwrap();
    assert_eq!(removed_rows, 0);
    let kept_rows: i64 = sql.query_row("SELECT count(*) FROM inventory_rows WHERE source='a' AND key=?1", [&kept], |row| row.get(0)).unwrap();
    assert_eq!(kept_rows, 1);
}

#[test]
fn prune_past_its_budget_stops_keeps_the_cursor_and_returns_ok() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    for i in 0..60 {
        db.save_receipt(&receipt(&format!("n{i:02}"), "c1", vec![], &[])).unwrap();
    }
    let ids: Vec<_> = (1..=7).map(|i| db.save_run(&run(&format!("k{i}"), "pass", &[]), &[]).unwrap()).collect();
    let budgeted = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap()
        .with_deadline(Deadline::new(Duration::ZERO));
    assert_eq!(budgeted.prune(&prune()), Ok(()));
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let cursor = || sql.query_row("SELECT count(*) FROM prune_cursor", [], |row| row.get::<_, i64>(0)).unwrap();
    assert_eq!(cursor(), 1);
    sql.execute("INSERT INTO row_hashes VALUES ('wt','unreferenced','hash')", []).unwrap();
    assert_eq!(db.output_for(&ids[0]).unwrap().as_deref(), Some("log"));
    assert_eq!(db.output_for(&ids[1]).unwrap().as_deref(), Some("log"));
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM row_hashes WHERE name='unreferenced'", [], |r| r.get(0)).unwrap(), 1);
    assert_eq!(db.prune(&prune()), Ok(()));
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM row_hashes WHERE name='unreferenced'", [], |r| r.get(0)).unwrap(), 0);
    for id in &ids[..5] {
        assert_eq!(db.output_for(id).unwrap(), None);
    }
    for (index, id) in ids[5..].iter().enumerate() {
        assert_eq!(db.output_for(id).unwrap().as_deref(), Some(if index == 1 { "log" } else { "" }));
        assert_eq!(db.observation_of(id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
    }
    assert_eq!(cursor(), 0);
}

#[test]
fn a_forgotten_result_on_a_deferred_code_goes_in_the_first_step() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let ids: Vec<_> = (0..32).map(|i| {
        db.save_run(&run(&format!("k{i:02}"), if i == 25 { "error" } else { "pass" }, &[]), &[]).unwrap()
    }).collect();
    assert_eq!(db.forget_test("a", &["k25".into()], None).unwrap(), 1);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let count = || sql.query_row::<i64, _, _>("SELECT count(*) FROM observations WHERE id=?1", [&ids[25]], |row| row.get(0)).unwrap();
    assert_eq!(count(), 1);
    let budgeted = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap()
        .with_deadline(Deadline::new(Duration::ZERO));
    assert_eq!(budgeted.prune(&prune()), Ok(()));
    assert_eq!(count(), 0);
    assert_eq!(db.output_for(&ids[26]).unwrap().as_deref(), Some("log"));
    assert_eq!(db.output_for(&ids[0]).unwrap(), None);
    assert_eq!(db.prune(&prune()), Ok(()));
    assert_eq!(db.output_for(&ids[26]).unwrap(), None);
    let cursor: i64 = sql.query_row("SELECT count(*) FROM prune_cursor", [], |row| row.get(0)).unwrap();
    assert_eq!(cursor, 0);
}

#[test]
fn replacing_a_deadline_keeps_the_unusable_mark() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap()
        .with_deadline(Deadline::new(Duration::ZERO));
    assert!(db.start_call(&support::start(1, 1, "/work")).is_ok() && db.hold_answered(&[], &[], &[]).is_ok());
    let db = db.with_deadline(Deadline::new(Deadline::DEFAULT));
    assert!(Unusable::of(&db.rows_of("a", "k").unwrap_err()).is_some(), "database");

    let mem = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    assert!(mem.start_call(&support::start(1, 1, "/work")).is_ok() && mem.hold_answered(&[], &[], &[]).is_ok());
    let mem = mem.with_deadline(Deadline::new(Deadline::DEFAULT));
    assert!(mem.rows_of("a", "k").err().as_deref().and_then(Unusable::of).is_some(), "memory");
}

#[test]
fn unreadable_error_does_not_keep_a_dispute_during_prune() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let error = db.save_run(&run("k1", "error", &[]), &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE outputs SET text=X'00ff' WHERE id=?1", [&error]).unwrap(), 1);
    let pass = db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
    let held = HeldTest { test: "a".into(), result: pass.clone(), outcome: "pass".into() };
    db.save_receipt(&receipt("n", "c1", vec![held], &[])).unwrap();
    for i in 2..=6 {
        db.save_run(&run(&format!("k{i}"), "pass", &[]), &[]).unwrap();
    }
    db.prune(&prune()).unwrap();
    assert_eq!(db.output_for(&error), Ok(None));
    assert_eq!(db.output_for(&pass).unwrap().as_deref(), Some(""));
    assert_eq!(db.observation_of(&pass).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
}

#[test]
fn older_versioned_pass_and_unreadable_error_in_a_kept_code_are_pruned() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let memory = Memory::default();
    for (store, connection) in [(&db as &dyn cjin_store::Store, Some(&sql)), (&memory as &dyn cjin_store::Store, None)] {
        let v1 = [("compiler".into(), "1".into())];
        let v2 = [("compiler".into(), "2".into())];
        let rows = [Row::new(WT, "k1", "k1")];
        let error = store.save_runs_made_with(&[run("k1", "error", &rows)], "cargo", "crates/a", &v1, &[]).unwrap().remove(0);
        if let Some(connection) = connection {
            assert_eq!(connection.execute("UPDATE outputs SET text=X'00ff' WHERE id=?1", [&error]).unwrap(), 1);
        }
        let pass = store.save_runs_made_with(&[run("k1", "pass", &rows)], "cargo", "crates/a", &v1, &[]).unwrap().remove(0);
        for key in ["k2", "k3", "k4", "k5"] {
            store.save_runs_made_with(&[run(key, "pass", &[Row::new(WT, key, key)])], "cargo", "crates/a", &v2, &[]).unwrap();
        }
        store.prune(&Prune { versions: vec![(("cargo".into(), "crates/a".into()), v2.to_vec())], ..prune() }).unwrap();
        assert_eq!(store.output_for(&pass).unwrap(), None);
        assert_eq!(store.output_for(&error), Ok(None));
        assert!(store.rows_of("a", "k1").unwrap().is_empty());
    }
}

#[test]
fn a_forgotten_result_goes_while_its_old_receipt_stays() {
    support::both_handles_inspected(|open, _, sql| {
        let db = open();
        let id = db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
        let held = HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() };
        let receipt_id = db.save_receipt(&receipt("n", "c1", vec![held], &[])).unwrap();
        assert_eq!(db.clear_tests(&["a".into()]).unwrap(), 1);
        let newer: Vec<_> = (2..=7).map(|i| db.save_run(&run(&format!("k{i}"), "pass", &[]), &[]).unwrap()).collect();
        support::assert_observation_rows(sql, &id, 1);
        assert_eq!(db.prune_all(&prune()).unwrap().results, 5);
        support::assert_observation_rows(sql, &id, 0);
        for kept in &newer[4..] { assert!(db.observation_of(kept).unwrap().is_some()); }
        assert!(db.receipt(&receipt_id).unwrap().is_some());
    });
}

#[test]
fn third_code_removes_the_oldest_passing_result() {
    both(|db| {
        let mut ids = Vec::new();
        for key in ["k1", "k2", "k3"] {
            ids.push(db.save_run(&run(key, "pass", &[Row::new(WT, key, key)]), &[]).unwrap());
        }
        let second = db.save_run(&run("k3", "pass", &[Row::new(WT, "k3", "k3")]), &[]).unwrap();
        db.prune(&prune()).unwrap();
        assert_eq!(db.output_for(&ids[2]).unwrap().as_deref(), Some(""));
        assert_eq!(db.output_for(&second).unwrap().as_deref(), Some("log"));
        assert_eq!(db.rows_of("a", "k1").unwrap(), []);
        assert!(!db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k1".into())));
        assert_eq!(db.output_for(&ids[0]).unwrap(), None);
        for (key, id) in ["k2", "k3"].iter().zip(&ids[1..]) {
            assert_eq!(db.rows_of("a", key).unwrap(), [Row::new(WT, *key, *key)]);
            assert!(db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), (*key).into())));
            assert_eq!(db.output_for(id).unwrap().as_deref(), Some(""), "{key}");
            assert_eq!(db.observation_of(id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
        }
    });
}

#[test]
fn failures_age_out_regardless_of_newer_outcomes() {
    for (outcome, remains) in [("pass", false), ("fail", false)] {
        both(|db| {
            let rows = [Row::new(WT, "old", "old")];
            let id = db.save_run(&run("k1", "fail", &rows), &[]).unwrap();
            db.save_run(&run("k2", outcome, &[Row::new(WT, "k2", "k2")]), &[]).unwrap();
            assert_eq!(db.rows_of("a", "k1").unwrap(), rows);
            assert_eq!(db.output_for(&id).unwrap().as_deref(), Some("log"));
            for key in ["k3", "k4", "k5", "k6", "k7"] {
                db.save_run(&run(key, outcome, &[Row::new(WT, key, key)]), &[]).unwrap();
            }
            db.prune(&prune()).unwrap();
            assert_eq!(db.output_for(&id).unwrap().is_some(), remains, "newer outcome={outcome}");
            assert_eq!(!db.rows_of("a", "k1").unwrap().is_empty(), remains, "newer outcome={outcome}");
        });
    }
}

#[test]
fn newest_failure_error_or_dispute_survives_a_toolchain_change() {
    for (case, outcomes) in [("failure", &["fail"][..]), ("error", &["error"][..]), ("dispute", &["pass", "fail"][..])] {
        both(|db| {
            let v1 = [("compiler".into(), "1".into())];
            let v2 = [("compiler".into(), "2".into())];
            let mut first = String::new();
            for key in ["k1", "k2", "k3", "k4", "k5"] {
                let id = db.save_runs_made_with(&[run(key, "pass", &[Row::new(WT, key, key)])], "cargo", "crates/a", &v1, &[]).unwrap().remove(0);
                if key == "k1" { first = id; }
            }
            let rows = [Row::new(WT, "k6", "k6")];
            let ids: Vec<_> = outcomes.iter().map(|outcome| {
                db.save_runs_made_with(&[run("k6", outcome, &rows)], "cargo", "crates/a", &v1, &[]).unwrap().remove(0)
            }).collect();
            db.prune(&Prune { versions: vec![(("cargo".into(), "crates/a".into()), v2.to_vec())], ..prune() }).unwrap();
            for id in &ids {
                assert_eq!(db.output_for(id).unwrap().as_deref(), Some("log"), "{case}");
            }
            assert_eq!(db.rows_of("a", "k6").unwrap(), rows, "{case}");
            assert!(db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k6".into())), "{case}");
            assert_eq!(db.output_for(&first).unwrap(), None, "{case}");
        });
    }
}

#[test]
fn errors_and_disputes_age_out_whole() {
    for (key, outcomes) in [("error", &["error"][..]), ("dispute", &["pass", "fail"][..])] {
        both(|db| {
            let rows = [Row::new(WT, key, "old")];
            let ids: Vec<_> = outcomes.iter().map(|outcome| db.save_run(&run(key, outcome, &rows), &[]).unwrap()).collect();
            for newer in ["k1", "k2", "k3", "k4", "k5"] {
                db.save_run(&run(newer, "pass", &[Row::new(WT, newer, newer)]), &[]).unwrap();
            }
            db.prune(&prune()).unwrap();
            assert_eq!(db.rows_of("a", key).unwrap(), [], "{key}");
            assert!(!db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), key.into())), "{key}");
            for id in &ids {
                assert_eq!(db.output_for(id).unwrap(), None, "{key}");
            }
        });
    }
}

#[test]
fn skipped_and_real_errors_age_out() {
    both_kinds(|_, db| {
        let skipped = db.save_runs_made_with(&[SavedRun {
            test: "sw:a", output: "the test was skipped when run, so it proves nothing",
            ..run("skip", "error", &[Row::new(WT, "skip", "skip")])
        }], "swift-run", "", &[("tool".into(), "1".into())], &[]).unwrap().remove(0);
        let error = db.save_run(&SavedRun {
            test: "sw:a", output: "boom",
            ..run("error", "error", &[Row::new(WT, "error", "error")])
        }, &[]).unwrap();
        for key in ["k1", "k2", "k3", "k4", "k5", "k6"] {
            db.save_run(&SavedRun { test: "sw:a", ..run(key, "pass", &[Row::new(WT, key, key)]) }, &[]).unwrap();
        }
        db.prune(&prune()).unwrap();
        assert_eq!(db.output_for(&skipped).unwrap(), None);
        assert_eq!(db.output_for(&error).unwrap(), None);
    });
}

#[test]
fn skip_only_codes_keep_the_two_newest() {
    both(|db| {
        let ids: Vec<_> = ["k1", "k2", "k3"].into_iter().map(|key| {
            db.save_run(&run(key, "skipped", &[]), &[]).unwrap()
        }).collect();
        db.prune(&prune()).unwrap();
        let outcome = |id: &String| db.observation_of(id).unwrap().map(|kept| kept.outcome);
        assert_eq!(outcome(&ids[0]), None);
        assert_eq!(outcome(&ids[1]), Some(StoredOutcome::Skip));
        assert_eq!(outcome(&ids[2]), Some(StoredOutcome::Skip));
    });
}

#[test]
fn skip_retention_keeps_two_results_before_later_skips() {
    both(|db| {
        let keys = ["k1", "k2", "k3"];
        let ids: Vec<_> = keys.iter().map(|key| {
            db.save_run(&run(key, "pass", &[Row::new(WT, *key, *key)]), &[]).unwrap()
        }).collect();
        for key in ["s1", "s2"] {
            db.save_run(&run(key, "skipped", &[]), &[]).unwrap();
        }
        db.prune(&prune()).unwrap();
        assert_eq!(db.output_for(&ids[0]).unwrap(), None);
        assert_eq!(db.rows_of("a", "k1").unwrap(), []);
        for (key, id) in keys[1..].iter().zip(&ids[1..]) {
            assert_eq!(db.output_for(id).unwrap().as_deref(), Some(if *key == "k3" { "log" } else { "" }), "{key}");
            assert_eq!(db.observation_of(id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()), "{key}");
            assert_eq!(db.rows_of("a", key).unwrap(), [Row::new(WT, *key, *key)], "{key}");
        }
    });
}

#[test]
fn skip_retention_removes_old_skip_and_keeps_two_results() {
    both(|db| {
        let old_skip = db.save_run(&run("s0", "skipped", &[]), &[]).unwrap();
        let keys = ["r1", "r2", "r3"];
        let ids: Vec<_> = keys.iter().map(|key| {
            db.save_run(&run(key, "pass", &[Row::new(WT, *key, *key)]), &[]).unwrap()
        }).collect();
        let recent_skip = db.save_run(&run("s1", "skipped", &[]), &[]).unwrap();
        db.prune(&prune()).unwrap();
        assert_eq!(db.output_for(&old_skip).unwrap(), None);
        assert_eq!(db.output_for(&recent_skip).unwrap().as_deref(), Some("log"));
        assert_eq!(db.output_for(&ids[0]).unwrap(), None);
        assert_eq!(db.rows_of("a", "r1").unwrap(), []);
        for (key, id) in keys[1..].iter().zip(&ids[1..]) {
            assert_eq!(db.output_for(id).unwrap().as_deref(), Some(if *key == "r3" { "log" } else { "" }), "{key}");
            assert_eq!(db.observation_of(id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()), "{key}");
            assert_eq!(db.rows_of("a", key).unwrap(), [Row::new(WT, *key, *key)], "{key}");
        }
    });
}

#[test]
fn skip_retention_keeps_two_results_before_a_legacy_skip_error() {
    both_kinds(|_, db| {
        let keys = ["k1", "k2", "k3"];
        let ids: Vec<_> = keys.iter().map(|key| {
            db.save_run(&SavedRun { test: "sw:a", ..run(key, "pass", &[Row::new(WT, *key, *key)]) }, &[]).unwrap()
        }).collect();
        db.save_runs_made_with(&[SavedRun {
            test: "sw:a", output: "the test was skipped when run, so it proves nothing",
            ..run("s1", "error", &[])
        }], "swift-run", "", &[("tool".into(), "1".into())], &[]).unwrap();
        db.prune(&prune()).unwrap();
        assert_eq!(db.output_for(&ids[0]).unwrap(), None);
        assert_eq!(db.rows_of("sw:a", "k1").unwrap(), []);
        for (key, id) in keys[1..].iter().zip(&ids[1..]) {
            assert_eq!(db.output_for(id).unwrap().as_deref(), Some(if *key == "k3" { "log" } else { "" }), "{key}");
            assert_eq!(db.observation_of(id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()), "{key}");
            assert_eq!(db.rows_of("sw:a", key).unwrap(), [Row::new(WT, *key, *key)], "{key}");
        }
    });
}

#[test]
fn receipt_holds_its_exact_result_beyond_two_newer_codes() {
    both(|db| {
        let id = db.save_run(&run("k1", "pass", &[Row::new(WT, "k1", "k1")]), &[]).unwrap();
        let receipt = Receipt::new(
            "repo".into(), "zut".into(), "code".into(),
            [("a.rs".to_string(), "code".to_string())].into(), Default::default(),
            vec![HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() }],
            Default::default(),
        ).unwrap();
        db.save_receipt(&receipt).unwrap();
        let mut unheld = String::new();
        for key in ["k2", "k3", "k4"] {
            let saved = db.save_run(&run(key, "pass", &[Row::new(WT, key, key)]), &[]).unwrap();
            if key == "k2" { unheld = saved; }
        }
        db.prune(&prune()).unwrap();
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(""));
        assert_eq!(db.observation_of(&id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
        assert_eq!(db.rows_of("a", "k1").unwrap(), [Row::new(WT, "k1", "k1")]);
        assert!(db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k1".into())));
        assert_eq!(db.output_for(&unheld).unwrap(), None);
    });
}

#[test]
fn third_receipt_code_removes_the_oldest_receipt() {
    both(|db| {
        let mut ids = Vec::new();
        for code in ["c1", "c2", "c3"] {
            ids.push(db.save_receipt(&receipt("n", code, vec![], &[])).unwrap());
        }
        db.prune(&prune()).unwrap();
        assert_eq!(db.receipt_for("n", "zut", "c1").unwrap(), None);
        assert_eq!(db.receipt(&ids[0]).unwrap(), None);
        for (code, id) in ["c2", "c3"].iter().zip(&ids[1..]) {
            assert!(db.receipt_for("n", "zut", code).unwrap().is_some(), "{code}");
            assert!(db.receipt(id).unwrap().is_some(), "{code}");
        }
    });
}

#[test]
fn kept_parent_pins_an_old_child_receipt() {
    both(|db| {
        let child = db.save_receipt(&receipt("child", "c1", vec![], &[])).unwrap();
        let parent = db.save_receipt(&receipt("n", "parent", vec![], &[&child])).unwrap();
        let mut unheld = String::new();
        for code in ["c2", "c3", "c4", "c5", "c6", "c7"] {
            let id = db.save_receipt(&receipt("child", code, vec![], &[])).unwrap();
            if code == "c2" { unheld = id; }
        }
        db.prune(&prune()).unwrap();
        assert!(db.receipt(&parent).unwrap().is_some());
        assert!(db.receipt(&child).unwrap().is_some());
        assert!(db.receipt_for("child", "zut", "c1").unwrap().is_some());
        assert_eq!(db.receipt(&unheld).unwrap(), None);
    });
}

#[test]
fn removing_a_parent_releases_only_children_without_a_kept_parent() {
    both(|db| {
        let id = db.save_run(&run("old", "pass", &[Row::new(WT, "old", "old")]), &[]).unwrap();
        let held = HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() };
        let released = db.save_receipt(&receipt("child", "a", vec![held], &[])).unwrap();
        let pinned = db.save_receipt(&receipt("child", "b", vec![], &[])).unwrap();
        let parent = db.save_receipt(&receipt("parent", "old", vec![], &[&released, &pinned])).unwrap();
        for code in ["1", "2", "3"] {
            db.save_run(&run(code, "pass", &[Row::new(WT, code, code)]), &[]).unwrap();
            db.save_receipt(&receipt("child", code, vec![], &[])).unwrap();
        }
        db.save_receipt(&receipt("parent", "1", vec![], &[])).unwrap();
        db.prune(&prune()).unwrap();
        assert!(db.receipt(&released).unwrap().is_some());
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(""));
        assert_eq!(db.observation_of(&id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
        db.save_receipt(&receipt("parent", "2", vec![], &[&pinned])).unwrap();
        db.prune(&prune()).unwrap();
        assert_eq!(db.receipt(&parent).unwrap(), None);
        assert_eq!(db.receipt(&released).unwrap(), None);
        assert_eq!(db.output_for(&id).unwrap(), None);
        assert!(db.receipt(&pinned).unwrap().is_some());
    });
}

#[test]
fn removing_a_receipt_removes_the_old_result_only_it_held() {
    both(|db| {
        let id = db.save_run(&run("k1", "pass", &[Row::new(WT, "k1", "k1")]), &[]).unwrap();
        let held = HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() };
        let old = db.save_receipt(&receipt("n", "c1", vec![held], &[])).unwrap();
        for key in ["k2", "k3", "k4", "k5", "k6"] {
            db.save_run(&run(key, "pass", &[Row::new(WT, key, key)]), &[]).unwrap();
        }
        db.prune(&prune()).unwrap();
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(""));
        assert_eq!(db.observation_of(&id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
        for code in ["c2", "c3", "c4", "c5", "c6"] {
            db.save_receipt(&receipt("n", code, vec![], &[])).unwrap();
        }
        db.prune(&prune()).unwrap();
        assert_eq!(db.output_for(&id).unwrap(), None);
        assert_eq!(db.rows_of("a", "k1").unwrap(), []);
        assert_eq!(db.receipt(&old).unwrap(), None);
    });
}

#[test]
fn releasing_a_pass_also_removes_an_unheld_forgotten_error() {
    support::both_handles_inspected(|open, _, sql| {
        let db = open();
        let error = db.save_run(&run("k1", "error", &[Row::new(WT, "k1", "k1")]), &[]).unwrap();
        let pass = db.save_run(&run("k2", "pass", &[Row::new(WT, "k2", "k2")]), &[]).unwrap();
        let held = HeldTest { test: "a".into(), result: pass.clone(), outcome: "pass".into() };
        let old = db.save_receipt(&receipt("n", "c1", vec![held], &[])).unwrap();
        let newer: Vec<_> = ["k3", "k4", "k5", "k6", "k7"].into_iter()
            .map(|key| db.save_run(&run(key, "pass", &[Row::new(WT, key, key)]), &[]).unwrap()).collect();
        db.forget_test("a", &["k1".into()], None).unwrap();
        for code in ["c2", "c3", "c4", "c5", "c6"] {
            db.save_receipt(&receipt("n", code, vec![], &[])).unwrap();
        }
        support::assert_observation_rows(sql, &error, 1);
        assert_eq!(db.prune_all(&prune()).unwrap().results, 5);
        support::assert_observation_rows(sql, &error, 0);
        for kept in &newer[3..] { assert!(db.observation_of(kept).unwrap().is_some()); }
        assert_eq!(db.receipt(&old).unwrap(), None);
        assert_eq!(db.output_for(&pass).unwrap(), None);
    });
}

#[test]
fn group_lives_only_while_a_kept_set_reaches_it() {
    for keep_other in [true, false] {
        both(|db| {
            let members = [Row::new(WT, "member", "m")];
            let rows = [Row::new(GROUP, "g", "v")];
            let old = db.save_run(&SavedRun { group: Some(("g", "v", &members)), ..run("k1", "pass", &rows) }, &[]).unwrap();
            if keep_other {
                db.save_run(&SavedRun { test: "b", ..run("kept", "pass", &rows) }, &[]).unwrap();
            }
            for key in ["k2", "k3", "k4", "k5", "k6"] {
                db.save_run(&run(key, "pass", &[Row::new(WT, key, key)]), &[]).unwrap();
            }
            db.prune(&prune()).unwrap();
            let groups = db.groups_of(&[("g".into(), "v".into())]).unwrap();
            if keep_other {
                assert_eq!(groups.get(&("g".into(), "v".into())), Some(&members.to_vec()));
            } else {
                assert!(groups.is_empty());
            }
            assert_eq!(db.output_for(&old).unwrap(), None, "keep_other={keep_other}");
        });
    }
}

#[test]
fn prune_versions_are_scoped_to_runner_and_unknown_is_current() {
    let mut failed = Vec::new();
    for (reported, root, saved_root, unknown, outcome, output) in [
        ("cargo", "crates/a", "crates/a", false, None, None),
        ("pytest", "crates/a", "crates/a", false, Some("pass"), Some("")),
        ("cargo", "crates/b", "crates/a", false, Some("pass"), Some("")),
        ("cargo", "crates/a", "crates/a", true, Some("pass"), Some("")),
        ("cargo", "crates/b", "crates/a", true, Some("pass"), Some("")),
        ("cargo", "", "", false, Some("pass"), Some("")),
    ] {
        let result = std::panic::catch_unwind(|| both(|db| {
            let v1 = [("compiler".into(), "1".into())];
            let v2 = [("compiler".into(), "2".into())];
            let old = if unknown { db.save_run(&run("k1", "pass", &[]), &[]).unwrap() } else {
                db.save_runs_made_with(&[run("k1", "pass", &[])], "cargo", saved_root, &v1, &[]).unwrap()[0].clone()
            };
            db.save_runs_made_with(&[run("k2", "pass", &[])], "cargo", saved_root, &v2, &[]).unwrap();
            if root == "crates/b" {
                db.save_runs_made_with(&[SavedRun { test: "b", ..run("b", "pass", &[]) }], "cargo", "crates/b", &v2, &[]).unwrap();
            }
            db.prune(&Prune { versions: vec![((reported.into(), root.into()), v2.to_vec())], ..prune() }).unwrap();
            assert_eq!(db.observation_of(&old).unwrap().map(|row| row.outcome), outcome.map(|value| StoredOutcome::Result(value.into())), "{reported} {root} {saved_root} {unknown}");
            assert_eq!(db.output_for(&old).unwrap().as_deref(), output, "{reported} {root} {saved_root} {unknown}");
        }));
        if result.is_err() { failed.push(format!("{reported} {root:?} {saved_root:?} unknown={unknown}")); }
    }
    assert!(failed.is_empty(), "failed cases: {}", failed.join(", "));
}

#[test]
fn learned_versions_remove_older_results_only_from_their_root() {
    both(|db| {
        let v1 = [("compiler".into(), "1".into())];
        let v2 = [("compiler".into(), "2".into())];
        let a_old = db.save_runs_made_with(&[run("a-old", "pass", &[])], "cargo", "crates/a", &v1, &[]).unwrap()[0].clone();
        let b_ids = db.save_runs_made_with(&[
            SavedRun { test: "b", ..run("b-old", "pass", &[]) },
            SavedRun { test: "b", ..run("b-new", "pass", &[]) },
        ], "cargo", "crates/b", &v1, &[]).unwrap();
        db.save_runs_made_with(&[run("a-new", "pass", &[])], "cargo", "crates/a", &v2, &[]).unwrap();
        db.prune(&Prune { versions: vec![(("cargo".into(), "crates/a".into()), v2.to_vec())], ..prune() }).unwrap();
        assert_eq!(db.observation_of(&a_old).unwrap(), None);
        for id in &b_ids {
            assert_eq!(db.observation_of(id).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        }
    });
}

#[test]
fn runnerless_result_without_a_build_survives_prune_with_a_cjin_version() {
    both(|db| {
        let id = db.save_runs_made_with(
            &[run("k1", "pass", &[])], "", ".", &[("cjin".into(), "cjin 0.0.0 (0123456789ab)".into())], &[],
        ).unwrap()[0].clone();
        db.prune(&Prune {
            versions: vec![(("".into(), ".".into()), vec![("cjin".into(), "cjin 2.0.15 (exe-0123456789abcdef01234567)".into())])],
            ..prune()
        }).unwrap();
        assert_eq!(db.observation_of(&id).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
    });
}

#[test]
fn a_record_whose_time_cannot_be_read_survives_a_prune_until_its_test_saves_again_in_database() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let ids: Vec<_> = ["k1", "k2", "k3", "k4", "k5", "k6"].iter()
        .map(|key| db.save_run(&run(key, "pass", &[]), &[]).unwrap()).collect();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert!(sql.execute("UPDATE registrations SET time = 'never' WHERE test='a' AND key='k1'", []).unwrap() > 0);
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    db.prune(&prune()).unwrap();
    assert_eq!(db.output_for(&ids[0]).unwrap().as_deref(), Some("log"), "the unreadable-time record is kept");
    assert_eq!(db.output_for(&ids[1]).unwrap(), None, "the oldest readable record is aged out instead");
    let saved = db.save_runs_replacing(&[run("k1", "fail", &[])], "", "", &[], &[("a".into(), vec!["k1".into()])], &[], &[]).unwrap();
    assert_eq!(db.output_for(&ids[0]).unwrap(), None, "the next save replaces it");
    let registrations = db.registrations_of(&["a".into()]).unwrap();
    assert_eq!(registrations.latest_key.get("a"), Some(&cjin_store::Newest::Usable("k1".into())));
    assert!(registrations.missing.is_empty(), "{:?}", registrations.missing);
    let observations = db.observations_of(&["a".into()]).unwrap();
    let k1: Vec<_> = read(&observations[&("a".into(), "k1".into())]).iter().map(|o| (o.id.clone(), o.outcome.clone())).collect();
    assert_eq!(k1, [(saved[0].clone(), "fail".to_string())]);
}

#[test]
fn codes_whose_times_cannot_be_read_fill_the_newest_slots_and_a_readable_code_below_is_judged_in_database() {
    let readable: Vec<String> = (0..=cjin_store::KEPT_CODES - 2).map(|n| format!("r{n}")).collect();
    for (case, unreadable, removed) in [
        ("two unreadable over readable", vec!["u1", "u2"], Some("r0")),
        ("three unreadable alone", vec!["u1", "u2", "u3"], None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let mut ids = Vec::new();
        let saved = removed.map(|_| readable.clone()).unwrap_or_default();
        for key in saved.iter().map(String::as_str).chain(unreadable.iter().copied()) {
            ids.push((key.to_string(), db.save_run(&run(key, "pass", &[]), &[]).unwrap()));
        }
        drop(db);
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for key in &unreadable {
            assert!(sql.execute("UPDATE registrations SET time = 'never' WHERE test='a' AND key=?1", [key]).unwrap() > 0, "{case}");
        }
        drop(sql);
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        db.prune(&prune()).unwrap();
        for (key, id) in &ids {
            let kept = removed != Some(key.as_str());
            assert_eq!(db.output_for(id).unwrap().is_some(), kept, "{case}: {key}");
        }
    }
}

#[test]
fn a_run_saved_with_no_jin_build_reads_back_none_and_writes_no_build_set() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let memory = Memory::default();
    for store in [&memory as &dyn cjin_store::Store, &db as &dyn cjin_store::Store] {
        store.save_runs(&[run("k1", "pass", &[])], &[]).unwrap();
        let observations = store.observations_of(&["a".into()]).unwrap();
        let rows = read(&observations[&("a".into(), "k1".into())]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].cjin, None);
    }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let count: i64 = sql.query_row("SELECT count(*) FROM version_sets WHERE runner=''", [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn older_versions_do_not_use_current_code_slots() {
    both(|db| {
        let old = [("rustc".into(), "1".into())];
        let current = [("rustc".into(), "2".into())];
        let older = db.save_runs_made_with(&[run("k2", "pass", &[])], "cargo", "crates/a", &old, &[]).unwrap()[0].clone();
        let first = db.save_runs_made_with(&[run("k1", "pass", &[])], "cargo", "crates/a", &current, &[]).unwrap()[0].clone();
        for key in ["k3", "k4", "k5", "k6", "k8"] {
            db.save_runs_made_with(&[run(key, "pass", &[])], "cargo", "crates/a", &old, &[]).unwrap();
        }
        db.save_runs_made_with(&[run("k7", "pass", &[])], "cargo", "crates/a", &current, &[]).unwrap();
        db.prune(&Prune { versions: vec![(("cargo".into(), "crates/a".into()), current.to_vec())], ..prune() }).unwrap();
        assert_eq!(db.observation_of(&first).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
        assert!(db.output_for(&first).unwrap().is_some());
        assert_eq!(db.output_for(&older).unwrap(), None);
        assert!(db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k7".into())));
    });
}

#[test]
fn live_holder_and_newest_call_determine_retention() {
    for (kind, live, replaced) in [("folder", true, false), ("commit", true, false), ("folder", true, true), ("commit", true, true), ("folder", false, false)] {
        both(|db| {
            let id = db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
            let holder = Holder { folder: "/work/one".into(), commit: Some("head".into()), results: vec![id.clone()], receipts: vec![], listings: vec![] };
            db.start_call(&support::start(1, 1, holder.folder.to_str().unwrap())).unwrap();
            db.hold_answered(&["held".into()], &[], &[]).unwrap();
            db.close_call(Some(&holder)).unwrap();
            if replaced {
                let next = Holder { folder: if kind == "folder" { holder.folder.clone() } else { "/work/two".into() },
                    commit: if kind == "commit" { holder.commit.clone() } else { Some("other".into()) }, results: vec![], receipts: vec![], listings: vec![] };
                db.start_call(&support::start(2, 2, next.folder.to_str().unwrap())).unwrap();
                db.hold_answered(&["held".into()], &[], &[]).unwrap();
                db.close_call(Some(&next)).unwrap();
            }
            for key in ["k2", "k3", "k4", "k5", "k6"] { db.save_run(&run(key, "pass", &[]), &[]).unwrap(); }
            let set = Live { folders: if live && kind == "folder" { vec![holder.folder] } else { vec![] },
                commits: if live && kind == "commit" { vec![holder.commit.unwrap()] } else { vec![] } };
            db.prune(&Prune { live: Some(set), ..prune() }).unwrap();
            assert_eq!(db.observation_of(&id).unwrap().map(|row| row.outcome), (live && !replaced).then(|| cjin_store::StoredOutcome::Result("pass".into())), "{kind} {live} {replaced}");
            assert_eq!(db.output_for(&id).unwrap().is_some(), live && !replaced, "{kind} {live} {replaced}");
        });
    }
}

#[test]
fn a_holder_with_no_commit_records_the_folder_only() {
    for (folders, commits, kept) in [
        (vec!["/work".into()], vec![], true),
        (vec![], vec!["".into()], false),
    ] {
        both(|db| {
            let id = db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
            let holder = Holder { folder: "/work".into(), commit: None, results: vec![id.clone()], receipts: vec![], listings: vec![] };
            db.start_call(&support::start(1, 1, holder.folder.to_str().unwrap())).unwrap();
            db.hold_answered(&["held".into()], &[], &[]).unwrap();
            db.close_call(Some(&holder)).unwrap();
            for i in 2..=7 {
                db.save_run(&run(&format!("k{i}"), "pass", &[]), &[]).unwrap();
            }
            db.prune(&Prune { live: Some(Live { folders: folders.clone(), commits: commits.clone() }), ..prune() }).unwrap();
            assert_eq!(db.observation_of(&id).unwrap().map(|row| row.outcome), (kept).then(|| cjin_store::StoredOutcome::Result("pass".into())), "folders={folders:?} commits={commits:?}");
            assert_eq!(db.output_for(&id).unwrap().is_some(), kept, "folders={folders:?} commits={commits:?}");
        });
    }
}

#[test]
fn no_live_set_prunes_nothing() {
    both(|db| {
        let old = [("rustc".into(), "1".into())];
        let current = [("rustc".into(), "2".into())];
        let first = db.save_runs_made_with(&[run("k1", "pass", &[])], "cargo", "crates/a", &old, &[]).unwrap()[0].clone();
        let first_receipt = db.save_receipt(&receipt("n", "c1", vec![], &[])).unwrap();
        for i in 2..=7 {
            let key = format!("k{i}");
            db.save_runs_made_with(&[run(&key, "pass", &[])], "cargo", "crates/a", &current, &[]).unwrap();
            db.save_receipt(&receipt("n", &format!("c{i}"), vec![], &[])).unwrap();
        }
        db.prune(&Prune { versions: vec![(("cargo".into(), "crates/a".into()), current.to_vec())], live: None }).unwrap();
        assert_eq!(db.observation_of(&first).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("pass".into()));
        assert_eq!(db.output_for(&first).unwrap().as_deref(), Some("log"));
        assert!(db.receipt(&first_receipt).unwrap().is_some());
        for i in 1..=7 {
            assert!(db.receipt_for("n", "zut", &format!("c{i}")).unwrap().is_some());
        }
        assert_eq!(db.observations_of(&["a".into()]).unwrap().len(), 7);
    });
}

#[test]
fn live_holder_keeps_receipt_and_dispute_but_not_forgotten_result() {
    for kind in ["receipt", "dispute", "forgotten"] {
        support::both_handles_inspected(|open, _, sql| {
            let db = open();
            let pass = db.save_run(&run("k1", if kind == "forgotten" { "error" } else { "pass" }, &[]), &[]).unwrap();
            let fail = if kind == "dispute" { Some(db.save_run(&run("k1", "fail", &[]), &[]).unwrap()) } else { None };
            let old_receipt = if kind == "receipt" { Some(db.save_receipt(&receipt("n", "c1", vec![], &[])).unwrap()) } else { None };
            if kind == "forgotten" { db.forget_test("a", &["k1".into()], None).unwrap(); }
            let holder = Holder { folder: "/work".into(), commit: Some("head".into()),
                results: vec![fail.clone().unwrap_or_else(|| pass.clone())], receipts: old_receipt.iter().cloned().collect(), listings: vec![] };
            db.start_call(&support::start(1, 1, holder.folder.to_str().unwrap())).unwrap();
            db.hold_answered(&["held".into()], &[], &[]).unwrap();
            db.close_call(Some(&holder)).unwrap();
            let mut newer = Vec::new();
            for i in 2..=7 {
                newer.push(db.save_run(&run(&format!("k{i}"), "pass", &[]), &[]).unwrap());
                if kind == "receipt" { db.save_receipt(&receipt("n", &format!("c{i}"), vec![], &[])).unwrap(); }
            }
            if kind == "forgotten" { support::assert_observation_rows(sql, &pass, 1); }
            let removed = db.prune_all(&Prune { live: Some(Live { folders: vec![holder.folder], commits: vec![] }), ..prune() }).unwrap();
            if kind == "forgotten" {
                assert_eq!(removed.results, 5, "{kind}");
                support::assert_observation_rows(sql, &pass, 0);
                for kept in &newer[4..] { assert!(db.observation_of(kept).unwrap().is_some(), "{kind}"); }
            } else {
                assert_eq!(db.observation_of(&pass).unwrap().map(|row| row.outcome), Some(cjin_store::StoredOutcome::Result("pass".into())), "{kind}");
                assert!(db.output_for(&pass).unwrap().is_some(), "{kind}");
            }
            if let Some(id) = fail {
                assert_eq!(db.observation_of(&id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result("fail".into()));
                assert!(db.output_for(&id).unwrap().is_some());
            }
            if let Some(id) = old_receipt { assert!(db.receipt(&id).unwrap().is_some()); }
        });
    }
}

#[test]
fn prune_keeps_only_required_output() {
    for (case, outcome, dispute, expected) in [
        ("failure", "fail", false, "failure output"),
        ("error", "error", false, "failure output"),
        ("dispute pass", "pass", true, "failure output"),
        ("dispute failure", "fail", true, "failure output"),
        ("newest pass", "pass", false, "failure output"),
        ("older pass", "pass", false, ""),
    ] {
        both(|db| {
            let key = if case == "newest pass" { "new" } else { "old" };
            let id = db.save_run(&SavedRun { output: "failure output", ..run(key, outcome, &[]) }, &[]).unwrap();
            if dispute {
                db.save_run(&SavedRun { output: "dispute counterpart", ..run("old", if outcome == "pass" { "fail" } else { "pass" }, &[]) }, &[]).unwrap();
            }
            if case != "newest pass" {
                db.save_run(&SavedRun { output: "newest output", ..run("new", "pass", &[]) }, &[]).unwrap();
            }
            db.prune(&prune()).unwrap();
            assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(expected), "{case}");
            assert_eq!(db.observation_of(&id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Result(outcome.into()), "{case}");
        });
    }
}

#[test]
fn prune_keeps_only_the_newest_skip_output() {
    for (case, first, second) in [("two codes", "s1", "s2"), ("one code", "s1", "s1")] {
        both(|db| {
            let older = db.save_run(&SavedRun { output: "older skip", ..run(first, "skipped", &[]) }, &[]).unwrap();
            let newest = db.save_run(&SavedRun { output: "newest skip", ..run(second, "skipped", &[]) }, &[]).unwrap();
            db.prune(&prune()).unwrap();
            assert_eq!(db.output_for(&older).unwrap().as_deref(), Some(""), "{case}");
            assert_eq!(db.output_for(&newest).unwrap().as_deref(), Some("newest skip"), "{case}");
            for id in [&older, &newest] {
                assert_eq!(db.observation_of(id).unwrap().unwrap().outcome, cjin_store::StoredOutcome::Skip, "{case}");
            }
        });
    }
}
