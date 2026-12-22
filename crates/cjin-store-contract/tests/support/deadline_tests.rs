// codechi:test zit
use super::*;
use std::time::{Duration, Instant};
use store_memory::Memory;

fn budgeted(limit: Duration, check: impl Fn(&dyn Store, Deadline)) {
    let deadline = Deadline::new(limit);
    check(&Memory::default().with_deadline(deadline.clone()), deadline);
    let dir = tempfile::tempdir().unwrap();
    let deadline = Deadline::new(limit);
    let db = open_store(dir.path(), "proof", Write).unwrap().with_deadline(deadline.clone());
    check(&db, deadline);
}

type Attempt = (&'static str, fn(&dyn Store) -> Option<String>);

const SAVES: &[Attempt] = &[
    ("start_call", |s| s.start_call(1, 1).err()),
    ("close_call", |s| s.close_call(1, None).err()),
    ("prune", |s| s.prune(&support::prune()).err()),
    ("save_runs", |s| s.save_run(&run("k", "pass", &[])).err()),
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
    let start = Instant::now().checked_sub(Duration::from_secs(2)).expect("the clock reaches 2 s back");
    budgeted(Duration::from_secs(1), |store, clone| {
        clone.spend(start);
        let error = store.rows_of("a", "k").unwrap_err();
        assert!(Unusable::of(&error).is_some());
        assert_eq!(error, store.save_run(&run("k", "pass", &[])).unwrap_err());
    });
    both(|store| {
        store.save_run(&run("k", "pass", &[])).unwrap();
        assert_eq!(store.registrations_of(&["a".into()]).unwrap().latest_key["a"], Newest::Usable("k".into()));
    });
}

#[test]
fn a_save_after_spent_reads_succeeds() {
    let hour = Duration::from_secs(3600);
    let Some(start) = Instant::now().checked_sub(hour) else { return };
    for &(call, attempt) in SAVES {
        budgeted(hour, |store, clone| {
            clone.spend(start);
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
            let next = store.save_run(&run("k", "pass", &[])).unwrap_err();
            let expected = format!("{call}: a save ran past its 0 s bound; the tests it would have answered run fresh");
            assert_eq!(Unusable::of(&next).map(|u| u.reason), Some(expected));
            assert_eq!(store.rows_of("a", "k").unwrap_err(), next, "{call}");
        });
    }
}

#[test]
fn a_broken_newest_set_answers_unusable_and_unrelated_reads_and_writes_go_on() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let rows = [Row::new(WT, "data", "old")];
    db.save_run(&run("k", "pass", &rows)).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE input_sets SET members='['; DELETE FROM input_members").unwrap();
    assert!(db.rows_of("a", "k").unwrap().is_empty());
    let regs = db.registrations_of(&["a".into()]).unwrap();
    assert!(regs.by_test.is_empty());
    assert_eq!(regs.latest_key, [("a".into(), Newest::Unusable)].into());
    assert_eq!(regs.duration_ms, [("a".into(), 42)].into());
    assert!(db.observations_of(&["other".into()]).unwrap().is_empty());
    db.save_run(&SavedRun { test: "other", ..run("new", "pass", &[]) }).unwrap();
    db.save_run(&run("k", "pass", &rows)).unwrap();
    assert_eq!(db.rows_of("a", "k").unwrap(), rows);
    assert_eq!(db.tests_for_paths("data", None).unwrap(), [("a".into(), "k".into())].into());
}

#[test]
fn a_spent_handle_does_not_recreate_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap().with_deadline(Deadline::new(Duration::ZERO));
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
    assert_eq!(db.save_run(&run("new", "pass", &[])).unwrap_err(), first);
    assert!(!path.exists());
}
