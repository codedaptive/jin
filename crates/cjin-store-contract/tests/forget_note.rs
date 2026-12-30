// codechi:test zit
mod support;

use ccsrv_db::OpenMode;
use cjin_store::{Deadline, History, Observations, Unusable};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use store_memory::Memory;
use support::{both, run};

#[test]
fn forget_test_note_cases() {
    for (case, note, keys, preclear, count, retained, findings) in [
        ("with note", Some("flaky rig"), vec!["k".to_string()], false, 1, false, vec![("forgotten", "flaky rig")]),
        ("without note", None, vec!["k".to_string()], false, 1, false, vec![]),
        ("empty keys", Some("flaky rig"), vec![], false, 0, true, vec![]),
        ("already forgotten", Some("flaky rig"), vec!["k".to_string()], true, 0, false, vec![]),
    ] {
        both(|db| {
            db.save_runs(&[run("k", "error", &[])], &[]).unwrap();
            if preclear {
                assert_eq!(db.forget_test("a", &["k".into()], None), Ok(1), "{case}");
            }
            assert_eq!(db.forget_test("a", &keys, note), Ok(count), "{case}");
            assert_eq!(db.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k".into())), retained, "{case}");
            let actual: Vec<_> = db.findings().unwrap().into_iter().filter(|(kind, _)| kind == "forgotten").collect();
            let expected: Vec<_> = findings.iter().map(|(kind, message)| (kind.to_string(), message.to_string())).collect();
            assert_eq!(actual, expected, "{case}");
        });
    }
}

#[test]
fn forget_test_note_insert_failure_rolls_back() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    db.save_runs(&[run("k", "error", &[])], &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse BEFORE INSERT ON findings BEGIN SELECT RAISE(ABORT, 'refused note'); END;").unwrap();
    let result = db.forget_test("a", &["k".into()], Some("flaky rig"));
    assert!(result.as_ref().err().is_some_and(|error| error.contains("refused note")), "got {result:?}");
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let observations = db.observations_of(&["a".into()]).unwrap();
    assert_eq!(support::read(observations.get(&("a".into(), "k".into())).unwrap()).iter().map(|o| o.outcome.as_str()).collect::<Vec<_>>(), vec!["error"]);
    assert!(!db.findings().unwrap().iter().any(|(kind, _)| kind == "forgotten"));
}

#[test]
fn forget_test_note_read_only_refusal_keeps_observation() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    db.save_runs(&[run("k", "error", &[])], &[]).unwrap();
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::ReadOnly).unwrap();
    assert!(db.forget_test("a", &["k".into()], Some("flaky rig")).is_err());
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let observations = db.observations_of(&["a".into()]).unwrap();
    assert_eq!(support::read(observations.get(&("a".into(), "k".into())).unwrap()).iter().map(|o| o.outcome.as_str()).collect::<Vec<_>>(), vec!["error"]);
    assert!(!db.findings().unwrap().iter().any(|(kind, _)| kind == "forgotten"));
}

#[test]
fn forget_test_note_latched_memory_refuses() {
    let mem = Memory::default();
    mem.save_runs(&[run("k", "error", &[])], &[]).unwrap();
    let mem = mem.with_deadline(Deadline::new(Duration::ZERO));
    assert!(mem.start_call(&support::start(1, 1, "/work")).is_ok() && mem.hold_answered(&[], &[], &[]).is_ok());
    let mem = mem.with_deadline(Deadline::new(Deadline::DEFAULT));
    let result = mem.forget_test("a", &["k".into()], Some("flaky rig"));
    assert!(result.as_ref().err().and_then(|error| Unusable::of(error)).is_some(), "got {result:?}");
}
