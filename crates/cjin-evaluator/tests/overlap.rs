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
