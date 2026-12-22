// codechi:test zit
mod support;

use ccsrv_db::OpenMode;
use cjin_store::{Deadline, History, Observation, Observations, SavedRun, Unusable, SKIPPED};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use store_memory::Memory;
use support::{both, run};

#[test]
fn replaced_in_one_write() {
    both(|db| {
        db.save_runs(&[run("k", "fail", &[]), run("k", "error", &[])]).unwrap();
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]);
        assert!(result.is_ok(), "replacement should succeed, got {result:?}");
        let ids = result.unwrap();
        assert_eq!(ids.len(), 1, "one id for the saved run");
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 1, "only the replaced key should remain");
        assert_eq!(observations.get(&("a".into(), "k".into())), Some(&vec![Observation {
            id: ids[0].clone(), outcome: "pass".into(),
        }]), "the new pass must replace both older results");
    });
}

#[test]
fn other_code_untouched() {
    both(|db| {
        let ids = db.save_runs(&[
            run("k", "error", &[]),
            run("other", "fail", &[]),
            SavedRun { test: "b", ..run("k", "error", &[]) },
        ]).unwrap();
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]);
        assert!(result.is_ok(), "replacement should succeed, got {result:?}");
        let saved = result.unwrap();
        assert_eq!(saved.len(), 1, "one id for the saved run");
        let observations = db.observations_of(&["a".into(), "b".into()]).unwrap();
        assert_eq!(observations.len(), 3, "only the three seeded test/key pairs should remain");
        for (test, key, id, outcome) in [
            ("a", "k", &saved[0], "pass"),
            ("a", "other", &ids[1], "fail"),
            ("b", "k", &ids[2], "error"),
        ] {
            assert_eq!(observations.get(&(test.into(), key.into())), Some(&vec![Observation {
                id: id.clone(), outcome: outcome.into(),
            }]), "unexpected results for {test}/{key}");
        }
    });
}

#[test]
fn two_saves_in_one_call_both_stand() {
    both(|db| {
        let a = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]).unwrap();
        let b = db.save_runs_replacing(&[run("k", "fail", &[])], &[("a".into(), vec!["k".into()])], &a).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k".into())).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![a[0].clone(), b[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "both results from the same call must stand");
    });
}

#[test]
fn skip_forgets_older_pass_keeps_failure() {
    both(|db| {
        let old = db.save_runs(&[run("k", "pass", &[]), run("k", "fail", &[])]).unwrap();
        let s = db.save_runs_replacing(&[run("k", SKIPPED, &[])], &[("a".into(), vec!["k".into()])], &[]).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k".into())).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![old[1].clone(), s[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "the skip must replace the pass but retain the failure");
    });
}

#[test]
fn failed_save_keeps_the_old() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let old_id = db.save_run(&run("k", "fail", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse_outputs BEFORE INSERT ON outputs BEGIN SELECT RAISE(ABORT, 'replacing refused'); END;").unwrap();
    let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]);
    assert!(matches!(&result, Err(error) if error.contains("replacing refused")),
        "replacement must fail at the output write with replacing refused, got {result:?}");
    sql.execute_batch("DROP TRIGGER refuse_outputs;").unwrap();
    drop(db);
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let observations = db.observations_of(&["a".into()]).unwrap();
    assert_eq!(observations.len(), 1, "the failed replacement must leave only the old key");
    assert_eq!(observations.get(&("a".into(), "k".into())), Some(&vec![Observation {
        id: old_id, outcome: "fail".into(),
    }]), "the failed replacement must preserve the old fail and save nothing new");

    let mem = Memory::default();
    mem.save_run(&run("k", "fail", &[])).unwrap();
    let mem = mem.with_deadline(Deadline::new(Duration::ZERO));
    assert!(mem.start_call(1, 1).is_ok());
    let mem = mem.with_deadline(Deadline::new(Deadline::DEFAULT));
    let result = mem.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]);
    assert!(result.as_ref().err().and_then(|e| Unusable::of(e)).is_some(),
        "a replacing save on an unusable memory store must refuse as unusable, got {result:?}");
}
