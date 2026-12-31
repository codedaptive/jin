// codechi:test zit
mod support;
use ccsrv_db::OpenMode;
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::{Row, WT};
use cjin_store::{Deadline, History, Observations, Prune, Receipts, SavedRun, Store, StoredOutcome, Unusable};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use store_memory::Memory;
use support::{both, prune, read, run};

fn receipt(code: &str, tests: Vec<HeldTest>) -> Receipt {
    Receipt::new("node".into(), "zut".into(), code.into(), Default::default(), Default::default(), tests, vec![]).unwrap()
}

fn receipt_with_children(node: &str, code: &str, children: &[&str]) -> Receipt {
    Receipt::new(
        node.into(), "zut".into(), code.into(), Default::default(), Default::default(), vec![],
        children.iter().map(|c| (c.to_string(), "pass".to_string())).collect(),
    ).unwrap()
}

#[test]
fn a_resaved_child_and_its_own_child_are_kept_while_their_parent_is_kept() {
    both(|store| {
        let y = store.save_receipt(&receipt_with_children("y", "c0", &[])).unwrap();
        let child = receipt_with_children("c", "c0", &[&y]);
        let c = store.save_receipt(&child).unwrap();
        let p = store.save_receipt(&receipt_with_children("p", "c0", &[&c])).unwrap();
        for code in ["c1", "c2"] {
            store.save_receipt(&receipt_with_children("y", code, &[])).unwrap();
        }
        let older = store.save_receipt(&receipt_with_children("c", "c1", &[])).unwrap();
        assert_eq!(store.save_receipt(&child).unwrap(), c);
        for code in ["c2", "c3"] {
            store.save_receipt(&receipt_with_children("c", code, &[])).unwrap();
        }
        for removed in [1, 0] {
            assert_eq!(store.prune_all(&prune()).unwrap().receipts, removed);
            assert!(store.receipt(&older).unwrap().is_none());
            for id in [&y, &c, &p] {
                assert!(store.receipt(id).unwrap().is_some());
            }
        }
    });
}

#[test]
fn prune_all_removes_unkept_records_and_reports_counts() {
    let check = |store: &dyn Store, database| {
        let head = "h".repeat(32768);
        let tail = "t".repeat(32768);
        let middle = format!("the test was skipped when run, so it proves nothing{}", "x".repeat(200000));
        let text = format!("{head}\n{middle}\n{tail}");
        let stored = format!("{head}\n[jin: 200053 characters cut]\n{tail}");
        let mut results = Vec::new();
        for key in ["k1", "k2", "k3", "k4", "k5", "k6", "k7"] {
            results.push(store.save_run(&SavedRun { output: &text, ..run(key, "pass", &[]) }, &[]).unwrap());
        }
        let mut receipts = Vec::new();
        for code in ["c1", "c2", "c3", "c4", "c5", "c6"] {
            receipts.push(store.save_receipt(&receipt(code, vec![])).unwrap());
        }
        let removed = store.prune_all(&prune()).unwrap();
        assert_eq!((removed.results, removed.receipts, removed.outputs), (5, 4, 6));
        for id in &results[..5] { assert_eq!(store.output_for(id).unwrap(), None); }
        assert_eq!(store.output_for(&results[5]).unwrap().as_deref(), Some(""));
        assert_eq!(store.output_for(&results[6]).unwrap().as_deref(), Some(stored.as_str()));
        for id in &receipts[..4] { assert!(store.receipt(id).unwrap().is_none()); }
        for id in &receipts[4..] { assert!(store.receipt(id).unwrap().is_some()); }
        assert_eq!(removed.vacuum_error, None);
        assert!(store.start_call(&support::start(1, 1, "/work")).is_ok() && store.hold_answered(&[], &[], &[]).is_ok());
        if database {
            assert!(removed.vacuumed);
            assert!(removed.bytes_after < removed.bytes_before);
        } else {
            assert!(!removed.vacuumed);
            assert_eq!((removed.bytes_before, removed.bytes_after), (0, 0));
        }
    };
    check(&Memory::default(), false);
    let dir = tempfile::tempdir().unwrap();
    check(&open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap(), true);
}

#[test]
fn prune_all_keeps_an_older_pass_readable_after_emptying_its_output() {
    both(|store| {
        let older = store.save_run(&run("key", "pass", &[]), &[]).unwrap();
        store.save_run(&run("key", "pass", &[]), &[]).unwrap();
        let first = store.prune_all(&prune()).unwrap();
        assert_eq!((first.results, first.outputs), (0, 1));
        assert_eq!(store.observation_of(&older).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
        assert_eq!(store.output_for(&older).unwrap().as_deref(), Some(""));
        assert_eq!(store.unread_calls(), vec![]);
        let second = store.prune_all(&prune()).unwrap();
        assert_eq!((second.results, second.receipts, second.outputs), (0, 0, 0));
        assert_eq!(store.unread_calls(), vec![]);
    });
}

#[test]
fn prune_all_cleans_receipt_tests() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let result = store.save_run(&run("k", "pass", &[]), &[]).unwrap();
    let held = HeldTest { test: "a".into(), result, outcome: "pass".into() };
    let id = store.save_receipt(&receipt("c1", vec![held])).unwrap();
    for code in ["c2", "c3", "c4", "c5", "c6"] { store.save_receipt(&receipt(code, vec![])).unwrap(); }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM receipt_tests WHERE receipt=?1", [&id], |r| r.get(0)).unwrap(), 1);
    store.prune_all(&prune()).unwrap();
    assert!(store.receipt(&id).unwrap().is_none());
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM receipt_tests WHERE receipt=?1", [&id], |r| r.get(0)).unwrap(), 0);
}

#[test]
fn prune_all_keeps_the_newest_failure() {
    both(|store| {
        let old = [("compiler".into(), "1".into())];
        let new = [("compiler".into(), "2".into())];
        let pass = store.save_runs_made_with(&[run("previous", "pass", &[])], "cargo", "crates/a", &old, &[]).unwrap().remove(0);
        let id = store.save_runs_made_with(&[run("old", "fail", &[])], "cargo", "crates/a", &old, &[]).unwrap().remove(0);
        store.prune_all(&Prune { versions: vec![(("cargo".into(), "crates/a".into()), new.to_vec())], ..prune() }).unwrap();
        assert_eq!(store.output_for(&pass).unwrap(), None);
        assert_eq!(store.output_for(&id).unwrap().as_deref(), Some("log"));
    });
}

#[test]
fn prune_all_removes_a_replaced_failure() {
    both(|store| {
        store.save_run(&run("key", "fail", &[]), &[]).unwrap();
        store.save_runs_replacing(&[run("key", "pass", &[])], "cargo", "crates/a", &[],
            &[("a".into(), vec!["key".into()])], &[], &[]).unwrap();
        assert_eq!(store.prune_all(&prune()).unwrap().results, 1);
    });
}

#[test]
fn prune_all_requires_live_folders_and_branches() {
    both(|store| {
        assert_eq!(store.prune_all(&Prune { live: None, ..prune() }).unwrap_err(),
            "prune_all: git did not name the live folders and branches; nothing removed");
    });
}

#[test]
fn prune_all_refuses_a_latched_handle() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_deadline(Deadline::new(Duration::ZERO));
    let mem = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    for store in [&db as &dyn cjin_store::Store, &mem] {
        assert!(Unusable::of(&store.rows_of("a", "k").unwrap_err()).is_some());
        assert!(Unusable::of(&store.prune_all(&prune()).unwrap_err()).is_some());
    }
}

#[test]
fn a_prune_all_meeting_a_held_prune_lock_removes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let first = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let second = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let ids: Vec<_> = ["k1", "k2", "k3", "k4", "k5", "k6", "k7"].iter()
        .map(|key| first.save_run(&run(key, "pass", &[]), &[]).unwrap()).collect();
    let lock = std::fs::File::create(cjin_store_db::store_path(dir.path(), "proof").with_extension("prune-lock")).unwrap();
    lock.try_lock().unwrap();
    let result = second.prune_all(&prune());
    assert!(result.is_err(), "competing prune unexpectedly succeeded: {result:?}");
    let error = result.unwrap_err();
    assert_eq!(Unusable::of(&error).unwrap().reason, Unusable::PRUNE_RUNNING);
    let fresh = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    for id in &ids { assert_eq!(fresh.output_for(id).unwrap().as_deref(), Some("log")); }
    drop(lock);
    let fresh = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    fresh.prune_all(&prune()).unwrap();
    for id in &ids[..5] { assert_eq!(fresh.output_for(id).unwrap(), None); }
    assert_eq!(fresh.output_for(&ids[5]).unwrap().as_deref(), Some(""));
    assert_eq!(fresh.output_for(&ids[6]).unwrap().as_deref(), Some("log"));
    assert!(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().prune_all(&prune()).is_ok());
}

#[test]
fn prune_all_keeps_old_uncut_skip_whole() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let id = db.save_run(&run("old", "error", &[]), &[]).unwrap();
    let text = format!("the runner did not run exactly one test: 1 skipped\n{}", "z".repeat(70_000));
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE outputs SET text=?1 WHERE id=?2", rusqlite::params![text, id]).unwrap(), 1);
    db.prune_all(&prune()).unwrap();
    assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(text.as_str()));
    assert_eq!(db.observation_of(&id).unwrap().unwrap().outcome, StoredOutcome::Skip);
    let seen = db.observations_of(&["a".into()]).unwrap();
    assert_eq!(read(&seen[&("a".into(), "old".into())])[0].outcome, "skipped");
}

#[test]
fn prune_walk_keeps_newest_listings_per_root() {
    for all in [false, true] {
        both(|store| {
            for key in ["k1", "k2", "k3", "k4"] {
                store.save_inventory_needing("a", key, &[Row::new(WT, "file", key)], &[], &[], None, &[]).unwrap();
            }
            store.save_inventory_needing("b", "other", &[Row::new(WT, "file", "other")], &[], &[], None, &[]).unwrap();
            if all { store.prune_all(&prune()).unwrap(); } else { store.prune(&prune()).unwrap(); }
            let mut a: Vec<_> = store.inventories_of("a").unwrap().into_iter().map(|row| row.key).collect();
            a.sort();
            assert_eq!(a, ["k3", "k4"], "all={all}");
            let b: Vec<_> = store.inventories_of("b").unwrap().into_iter().map(|row| row.key).collect();
            assert_eq!(b, ["other"], "all={all}");
        });
    }
}
