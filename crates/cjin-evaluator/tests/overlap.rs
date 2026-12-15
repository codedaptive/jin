// codechi:test zut
use cjin_evaluator::watch::Changes;
use notify::{Event, EventHandler, EventKind};

#[test]
fn an_event_reaches_every_overlapping_test_but_no_later_one() {
    let top = std::env::current_dir().unwrap().canonicalize().unwrap();
    let mut changes = Changes::new(&top).unwrap();
    let start = std::time::SystemTime::now();
    changes.handle_event(Ok(Event::new(EventKind::Any).add_path(top.join("file"))));
    for _ in 0..2 {
        assert!(changes.since(start).0.contains("file"));
    }
    assert!(changes.since(std::time::SystemTime::now()).0.is_empty());
}

#[test]
fn a_worker_never_reuses_another_workers_cached_hash() {
    use cjin_evaluator::Evaluator;
    use cjin_rows::{RowSource, WT};
    let tmp = tempfile::tempdir().unwrap();
    let evaluator = Evaluator::new(tmp.path());
    let before = evaluator.now(WT, "file");
    std::fs::write(tmp.path().join("file"), "new").unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            assert_ne!(evaluator.now(WT, "file"), before);
            evaluator.forget();
        });
    });
    assert_eq!(evaluator.now(WT, "file"), before);
}

#[test]
fn overlapping_workers_see_cache_creation_without_counting_bytecode_as_an_edit() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut changes = Changes::new(&top).unwrap();
    let start = std::time::SystemTime::now();
    for name in ["lib/__pycache__", "lib/__pycache__/pool.pyc", "lib/pool.py"] {
        changes.handle_event(Ok(Event::new(EventKind::Any).add_path(top.join(name))));
    }
    assert_eq!(changes.since(start), (["lib/__pycache__".into(), "lib/pool.py".into()].into(), false));
    assert_eq!(changes.take(), (["lib/pool.py".into()].into(), false));
}
