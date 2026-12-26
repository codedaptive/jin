// codechi:test zit
mod support;

use ccsrv_db::OpenMode;
use cjin_store::{Deadline, History, Observations, SavedRun, Unusable};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use store_memory::Memory;
use support::{both, read, run};

#[test]
fn forget_passes_keeps_failures() {
    both(|db| {
        let ids = db.save_runs(&[
            run("k", "pass", &[]), run("k", "fail", &[]), run("k", "error", &[]), run("j", "pass", &[]),
        ]).unwrap();
        assert_eq!(db.forget_passes(&[("a".into(), vec!["k".into()])]), Ok(1), "forget the selected pass");
        assert_eq!(db.forget_passes(&[("a".into(), vec!["k".into()])]), Ok(0), "repeating the forget changes nothing");
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 2, "both keys retain observations");
        let mut kept: Vec<_> = observations.get(&("a".into(), "k".into())).map(read).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![ids[1].clone(), ids[2].clone()];
        kept.sort();
        expected.sort();
        assert_eq!(kept, expected, "the failure and error must remain");
        let other: Vec<_> = observations.get(&("a".into(), "j".into())).map(read).into_iter().flatten().map(|o| &o.id).collect();
        assert_eq!(other, vec![&ids[3]], "the pass for another key must remain");
    });
}

#[test]
fn forget_passes_other_tests_untouched() {
    both(|db| {
        let ids = db.save_runs(&[run("k", "pass", &[]), SavedRun { test: "b", ..run("k", "pass", &[]) }]).unwrap();
        assert_eq!(db.forget_passes(&[("a".into(), vec!["k".into()])]), Ok(1), "forget only the selected test's pass");
        let observations = db.observations_of(&["a".into(), "b".into()]).unwrap();
        assert!(!observations.contains_key(&("a".into(), "k".into())), "the selected pass must be forgotten");
        let other: Vec<_> = observations.get(&("b".into(), "k".into())).map(read).into_iter().flatten().map(|o| &o.id).collect();
        assert_eq!(other, vec![&ids[1]], "the other test's pass must remain");
    });
}

#[test]
fn failed_forget_keeps_all() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let ids = db.save_runs(&[run("k", "pass", &[]), SavedRun { test: "b", ..run("k", "pass", &[]) }]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse BEFORE UPDATE ON observations WHEN OLD.test = 'b' BEGIN SELECT RAISE(ABORT, 'refused forget'); END;").unwrap();
    let result = db.forget_passes(&[("a".into(), vec!["k".into()]), ("b".into(), vec!["k".into()])]);
    assert!(result.as_ref().err().is_some_and(|error| error.contains("refused forget")),
        "the trigger must refuse the forget, got {result:?}");
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let observations = db.observations_of(&["a".into(), "b".into()]).unwrap();
    for (test, id) in [("a", &ids[0]), ("b", &ids[1])] {
        let actual: Vec<_> = observations.get(&(test.into(), "k".into())).map(read).into_iter().flatten().map(|o| &o.id).collect();
        assert_eq!(actual, vec![id], "failed forget must preserve the pass for {test}");
    }

    let mem = Memory::default();
    mem.save_runs(&[run("k", "pass", &[])]).unwrap();
    let mem = mem.with_deadline(Deadline::new(Duration::ZERO));
    assert!(mem.start_call(&support::start(1, 1, "/work")).is_ok() && mem.hold_answered(&[], &[], &[]).is_ok(), "the call must start before the deadline is restored");
    let mem = mem.with_deadline(Deadline::new(Deadline::DEFAULT));
    let result = mem.forget_passes(&[("a".into(), vec!["k".into()])]);
    let unusable = result.as_ref().err().and_then(|error| Unusable::of(error));
    assert!(unusable.is_some(), "an unusable memory store must refuse forget, got {result:?}");
    let following = mem.observations_of(&["a".into()]);
    assert_eq!(unusable, following.as_ref().err().and_then(|error| Unusable::of(error)),
        "the following read must refuse with the same unusable error");
}
