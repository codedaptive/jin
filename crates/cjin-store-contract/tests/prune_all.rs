// codechi:test zit
mod support;
use ccsrv_db::OpenMode;
use cjin_receipt::{HeldTest, Receipt};
use cjin_store::{Deadline, History, Observations, Prune, Receipts, SavedRun, Store, Unusable};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use store_memory::Memory;
use support::{both, prune, run};

fn receipt(code: &str, tests: Vec<HeldTest>) -> Receipt {
    Receipt::new("node".into(), "zut".into(), code.into(), Default::default(), Default::default(), tests, vec![]).unwrap()
}

#[test]
fn prune_all_removes_unkept_records_and_reports_counts() {
    let check = |store: &dyn Store, database| {
        let head = "h".repeat(32768);
        let tail = "t".repeat(32768);
        let middle = format!("the test was skipped when run{}", "x".repeat(200000));
        let text = format!("{head}\n{middle}\n{tail}");
        let stored = format!("{head}\n[jin: 200031 characters cut]\n{tail}");
        let mut results = Vec::new();
        for key in ["k1", "k2", "k3", "k4", "k5", "k6", "k7"] {
            results.push(store.save_run(&SavedRun { output: &text, ..run(key, "pass", &[]) }).unwrap());
        }
        let mut receipts = Vec::new();
        for code in ["c1", "c2", "c3", "c4", "c5", "c6"] {
            receipts.push(store.save_receipt(&receipt(code, vec![])).unwrap());
        }
        let removed = store.prune_all(&prune()).unwrap();
        assert_eq!((removed.results, removed.receipts, removed.outputs), (2, 1, 2));
        for id in &results[..2] { assert_eq!(store.output_for(id).unwrap(), None); }
        for id in &results[2..] { assert_eq!(store.output_for(id).unwrap().as_deref(), Some(stored.as_str())); }
        assert!(store.receipt(&receipts[0]).unwrap().is_none());
        for id in &receipts[1..] { assert!(store.receipt(id).unwrap().is_some()); }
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
    check(&open_store(dir.path(), "proof", OpenMode::Write).unwrap(), true);
}

#[test]
fn prune_all_settles_legacy_database_rows_memory_has_no_legacy_rows() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let head = "é".repeat(32768);
    let tail = "界".repeat(32768);
    let cases = [
        ("long_skip", format!("{head}\nthe test was skipped when run\n{tail}"),
            cjin_store::SKIPPED, format!("{head}\n[jin: 31 characters cut]\n{tail}")),
        ("long_error", format!("{head}\nreal error\n{tail}"),
            "error", format!("{head}\n[jin: 12 characters cut]\n{tail}")),
        ("short_skip", "the test was skipped when run".into(),
            cjin_store::SKIPPED, "the test was skipped when run".into()),
    ];
    for (test, output, _, _) in &cases {
        sql.execute("INSERT INTO registrations VALUES (?1,'key',42,'p',123)", [test]).unwrap();
        sql.execute("INSERT INTO observations VALUES (?1,?1,'key','error',0,123,'cjin',0)", [test]).unwrap();
        sql.execute("INSERT INTO outputs VALUES (?1,?2)", rusqlite::params![test, output]).unwrap();
    }
    sql.execute("DELETE FROM call_ids WHERE slot=2", []).unwrap();
    store.prune_all(&prune()).unwrap();
    for (test, _, outcome, output) in &cases {
        let observations = store.observations_of(&[(*test).into()]).unwrap();
        assert_eq!(observations[&((*test).into(), "key".into())][0].outcome, *outcome, "{test}");
        assert_eq!(store.output_for(test).unwrap().as_deref(), Some(output.as_str()), "{test}");
    }
}

#[test]
fn prune_all_keeps_an_already_cut_error_output() {
    let head = "h".repeat(32768);
    let tail = "t".repeat(32768);
    let text = format!("{head}{}{tail}", "m".repeat(134495));
    let expected = format!("{head}\n[jin: 134495 characters cut]\n{tail}");
    both(|store| {
        let id = store.save_run(&SavedRun { output: &text, ..run("key", "error", &[]) }).unwrap();
        store.prune_all(&prune()).unwrap();
        assert_eq!(store.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
        assert_eq!(cjin_store::output_cut(&expected), Some(134495));
    });
}

#[test]
fn prune_all_cleans_receipt_tests() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let result = store.save_run(&run("k", "pass", &[])).unwrap();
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
        let pass = store.save_runs_made_with(&[run("previous", "pass", &[])], "cargo", &old).unwrap().remove(0);
        let id = store.save_runs_made_with(&[run("old", "fail", &[])], "cargo", &old).unwrap().remove(0);
        store.prune_all(&Prune { versions: vec![("cargo".into(), new.to_vec())], ..prune() }).unwrap();
        assert_eq!(store.output_for(&pass).unwrap(), None);
        assert_eq!(store.output_for(&id).unwrap().as_deref(), Some("log"));
    });
}

#[test]
fn prune_all_removes_the_forgotten_newest_failure() {
    both(|store| {
        let id = store.save_run(&run("key", "fail", &[])).unwrap();
        store.forget_test("a", &["key".into()]).unwrap();
        store.prune_all(&prune()).unwrap();
        assert_eq!(store.output_for(&id).unwrap(), None);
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
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap().with_deadline(Deadline::new(Duration::ZERO));
    let mem = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    for store in [&db as &dyn cjin_store::Store, &mem] {
        assert!(Unusable::of(&store.rows_of("a", "k").unwrap_err()).is_some());
        assert!(Unusable::of(&store.prune_all(&prune()).unwrap_err()).is_some());
    }
}

#[test]
fn concurrent_prune_all_calls_leave_the_kept_results() {
    let dir = tempfile::tempdir().unwrap();
    let first = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let second = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let ids: Vec<_> = ["k1", "k2", "k3", "k4", "k5", "k6", "k7"].iter()
        .map(|key| first.save_run(&run(key, "pass", &[])).unwrap()).collect();
    std::thread::scope(|scope| {
        let a = scope.spawn(|| first.prune_all(&prune()));
        let b = scope.spawn(|| second.prune_all(&prune()));
        assert!(a.join().unwrap().is_ok());
        assert!(b.join().unwrap().is_ok());
    });
    for id in &ids[..2] { assert_eq!(first.output_for(id).unwrap(), None); }
    for id in &ids[2..] { assert_eq!(first.output_for(id).unwrap().as_deref(), Some("log")); }
}
