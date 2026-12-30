// codechi:test zit
use super::*;
use std::time::{Duration, Instant};
use store_memory::Memory;

fn budgeted(limit: Duration, check: impl Fn(&dyn Store, Deadline)) {
    let deadline = Deadline::new(limit);
    check(&Memory::default().with_deadline(deadline.clone()), deadline);
    let dir = tempfile::tempdir().unwrap();
    let deadline = Deadline::new(limit);
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap().with_deadline(deadline.clone());
    check(&db, deadline);
}

#[test]
fn hotfix_stop_read_budget_passed_reports_only_a_budget_latch() {
    for case in ["fresh", "budget", "save"] {
        budgeted(Duration::ZERO, |store, _| {
            match case {
                "budget" => {
                    let error = store.rows_of("a", "k").unwrap_err();
                    assert!(Unusable::of(&error).is_some());
                }
                "save" => {
                    store.start_call(&support::start(1, 1, "/work")).unwrap();
                    store.hold_answered(&[], &[], &[]).unwrap();
                    let error = store.rows_of("a", "k").unwrap_err();
                    assert_eq!(Unusable::of(&error).map(|u| u.reason), Some("hold_answered: a save ran past its 0 s bound".into()));
                }
                _ => {}
            }
            assert_eq!(store.read_budget_passed(), case == "budget", "{case}");
        });
    }
}

#[test]
fn hotfix_stop_read_budget_passed_is_false_after_database_faults() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let path = store_path(dir.path(), "proof");
    Connection::open(&path).unwrap().execute_batch("DROP TABLE registration_rows").unwrap();
    let error = db.rows_of("a", "k").unwrap_err();
    assert!(Unusable::of(&error).is_some(), "{error}");
    assert!(!db.read_budget_passed());
}

#[test]
fn hotfix_stop_read_window_replaces_only_a_budget_latch() {
    let hour = Duration::from_secs(3600);
    let start = Instant::now();
    for total in [hour, Duration::ZERO] {
        budgeted(hour, |store, deadline| {
            store.save_run(&run("k", "pass", &[]), &[]).unwrap();
            assert!(store.rows_of("a", "k").is_ok());
            deadline.spend(start, start + hour);
            assert!(Unusable::of(&store.rows_of("a", "k").unwrap_err()).is_some());
            assert!(store.read_window(total));
            assert!(!store.read_budget_passed());
            if total == Duration::ZERO {
                assert!(Unusable::of(&store.rows_of("a", "k").unwrap_err()).is_some());
                assert!(store.read_budget_passed());
            } else {
                assert_eq!(store.registrations_of(&["a".into()]).unwrap().latest_key["a"], Newest::Usable("k".into()));
                assert!(!store.read_budget_passed());
            }
        });
    }
    budgeted(hour, |store, _| {
        assert!(!store.read_window(hour));
        assert!(store.rows_of("a", "k").is_ok());
    });
    budgeted(Duration::ZERO, |store, _| {
        store.start_call(&support::start(1, 1, "/work")).unwrap();
        store.hold_answered(&[], &[], &[]).unwrap();
        let error = store.rows_of("a", "k").unwrap_err();
        assert!(Unusable::of(&error).is_some());
        assert!(!store.read_window(hour));
        assert_eq!(store.rows_of("a", "k").unwrap_err(), error);
    });
}

#[test]
fn hotfix_stop_prune_after_stop_preserves_budget_latch_and_prunes() {
    let hour = Duration::from_secs(3600);
    let start = Instant::now();
    budgeted(hour, |store, deadline| {
        let id = store.save_run(&run("k1", "pass", &[]), &[]).unwrap();
        assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 1);
        for key in ["k2", "k3", "k4", "k5", "k6", "k7"] {
            store.save_run(&run(key, "pass", &[]), &[]).unwrap();
        }
        assert_eq!(store.output_for(&id).unwrap(), None);
        deadline.spend(start, start + hour);
        assert!(Unusable::of(&store.rows_of("a", "k1").unwrap_err()).is_some());
        assert_eq!(store.prune_after_stop(&cjin_store::Prune { versions: vec![], live: None }), Ok(()));
        assert!(store.read_budget_passed());
        assert_eq!(store.prune_after_stop(&support::prune()), Ok(()));
        assert!(store.read_budget_passed());
        assert!(store.read_window(hour));
        assert_eq!(store.prune_all(&support::prune()).unwrap().results, 0);
    });
    budgeted(Duration::ZERO, |store, _| {
        store.start_call(&support::start(1, 1, "/work")).unwrap();
        store.hold_answered(&[], &[], &[]).unwrap();
        let error = store.rows_of("a", "k").unwrap_err();
        assert!(Unusable::of(&error).is_some());
        assert_eq!(store.prune_after_stop(&cjin_store::Prune { versions: vec![], live: None }).unwrap_err(), error);
        assert_eq!(store.prune_after_stop(&support::prune()).unwrap_err(), error);
        assert_eq!(store.rows_of("a", "k").unwrap_err(), error);
    });
}

#[test]
fn hotfix_stop_prune_after_stop_does_not_change_a_faulted_database() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let id = db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
    assert_eq!(db.clear_tests(&["a".into()]).unwrap(), 1);
    for key in ["k2", "k3", "k4", "k5", "k6", "k7"] {
        db.save_run(&run(key, "pass", &[]), &[]).unwrap();
    }
    let stopped = open_store(dir.path(), "proof", "proof", Write).unwrap().with_deadline(Deadline::new(Duration::ZERO));
    stopped.start_call(&support::start(1, 1, "/work")).unwrap();
    stopped.hold_answered(&[], &[], &[]).unwrap();
    let error = stopped.rows_of("a", "k").unwrap_err();
    assert!(Unusable::of(&error).is_some());
    assert_eq!(stopped.prune_after_stop(&support::prune()).unwrap_err(), error);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let output: String = sql.query_row("SELECT text FROM outputs WHERE id=?1", [&id], |row| row.get(0)).unwrap();
    assert_eq!(output, "log");
}

type Attempt = (&'static str, fn(&dyn Store) -> Option<String>);

const SAVES: &[Attempt] = &[
    ("hold_answered", |s| { s.start_call(&support::start(1, 1, "/work")).unwrap(); s.hold_answered(&[], &[], &[]).err() }),
    ("prune", |s| s.prune(&support::prune()).err()),
    ("save_runs", |s| s.save_run(&run("k", "pass", &[]), &[]).err()),
    ("update_faults", |s| s.update_faults(&[], &Default::default()).err()),
];

#[test]
fn reads_share_one_budget() {
    let cases: &[Attempt] = &[
        ("unclosed_calls", |s| s.unclosed_calls().err()),
        ("registrations_of", |s| s.registrations_of(&["a".into()]).err()),
        ("rows_of", |s| s.rows_of("a", "k").err()),
        ("observations_of", |s| s.observations_of(&["a".into()]).err()),
        ("readers", |s| s.readers(WT, "module").err()),
        ("tests_for_paths", |s| s.tests_for_paths("module", None).err()),
        ("groups_of", |s| s.groups_of(&[("g".into(), "v".into())]).err()),
        ("receipt_for", |s| s.receipt_for("n", "l", "c").err()),
        ("inventories_of", |s| s.inventories_of("py").err()),
        ("pending_of", |s| s.pending_of(&["a".into()]).err()),
    ];
    for &(call, attempt) in cases {
        budgeted(Duration::ZERO, |store, _| {
            let error = attempt(store).unwrap_or_else(|| panic!("{call} succeeded"));
            assert!(Unusable::of(&error).is_some(), "{call}: {error}");
            assert_eq!(error, store.rows_of("b", "other").unwrap_err());
        });
    }
    let start = Instant::now();
    budgeted(Duration::from_secs(1), |store, clone| {
        clone.spend(start, start + Duration::from_secs(2));
        let error = store.rows_of("a", "k").unwrap_err();
        assert!(Unusable::of(&error).is_some());
        assert_eq!(error, store.save_run(&run("k", "pass", &[]), &[]).unwrap_err());
    });
    both(|store| {
        store.save_run(&run("k", "pass", &[]), &[]).unwrap();
        assert_eq!(store.registrations_of(&["a".into()]).unwrap().latest_key["a"], Newest::Usable("k".into()));
    });
}

#[test]
fn a_save_after_spent_reads_succeeds() {
    let hour = Duration::from_secs(3600);
    let start = Instant::now();
    for &(call, attempt) in SAVES {
        budgeted(hour, |store, clone| {
            clone.spend(start, start + hour);
            assert_eq!(attempt(store), None, "{call}");
            assert!(Unusable::of(&store.rows_of("a", "k").unwrap_err()).is_some(), "{call}");
        });
    }
}

#[test]
fn a_save_past_its_bound_marks_the_handle() {
    for &(call, attempt) in SAVES {
        budgeted(Duration::ZERO, |store, _| {
            assert_eq!(attempt(store), None, "{call}");
            let next = store.save_run(&run("k", "pass", &[]), &[]).unwrap_err();
            let expected = format!("{call}: a save ran past its 0 s bound");
            assert_eq!(Unusable::of(&next).map(|u| u.reason), Some(expected));
            assert_eq!(store.rows_of("a", "k").unwrap_err(), next, "{call}");
        });
    }
}

#[test]
fn a_broken_newest_set_answers_unusable_and_unrelated_reads_and_writes_go_on() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let rows = [Row::new(WT, "data", "old")];
    db.save_run(&run("k", "pass", &rows), &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE input_sets SET members='['; DELETE FROM input_members").unwrap();
    assert!(db.rows_of("a", "k").unwrap().is_empty());
    let regs = db.registrations_of(&["a".into()]).unwrap();
    assert!(regs.by_test.is_empty());
    assert_eq!(regs.latest_key, [("a".into(), Newest::Unusable("k".into()))].into());
    assert_eq!(regs.duration_ms, [("a".into(), Some(42))].into());
    assert!(db.observations_of(&["other".into()]).unwrap().is_empty());
    db.save_run(&SavedRun { test: "other", ..run("new", "pass", &[]) }, &[]).unwrap();
    db.save_run(&run("k", "pass", &rows), &[]).unwrap();
    assert_eq!(db.rows_of("a", "k").unwrap(), rows);
    assert_eq!(db.tests_for_paths("data", None).unwrap(), [("a".into(), "k".into())].into());
}

#[cfg(unix)]
#[test]
fn a_spent_handle_does_not_recreate_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap().with_deadline(Deadline::new(Duration::ZERO));
    let path = store_path(dir.path(), "proof");
    std::fs::remove_file(&path).unwrap();
    for suffix in ["-wal", "-shm"] {
        let mut sidecar = path.clone().into_os_string();
        sidecar.push(suffix);
        if let Err(e) = std::fs::remove_file(sidecar) {
            assert_eq!(e.kind(), std::io::ErrorKind::NotFound);
        }
    }
    let first = db.rows_of("a", "k").unwrap_err();
    assert!(Unusable::of(&first).is_some());
    assert_eq!(db.save_run(&run("new", "pass", &[]), &[]).unwrap_err(), first);
    assert!(!path.exists());
}
