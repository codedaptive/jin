// codechi:test zit
mod support;

use ccsrv_db::OpenMode;
use cjin_store::{Deadline, History, Observation, Observations, RecordTime, SavedRun, Unusable, SKIPPED};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use store_memory::Memory;
use support::{both, both_kinds, read, run};

#[test]
fn replaced_in_one_write() {
    both(|db| {
        db.save_runs(&[run("k", "fail", &[]), run("k", "error", &[])]).unwrap();
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[]);
        assert!(result.is_ok(), "replacement should succeed, got {result:?}");
        let ids = result.unwrap();
        assert_eq!(ids.len(), 1, "one id for the saved run");
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 1, "only the replaced key should remain");
        assert!(matches!(read(&observations[&("a".into(), "k".into())]).as_slice(),
            [Observation { id, outcome, cjin: None, time: RecordTime::At(_), reason: None }] if id == &ids[0] && outcome == "pass"), "the new pass must replace both older results");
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
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[]);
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
            assert!(matches!(read(&observations[&(test.into(), key.into())]).as_slice(),
                [Observation { id: found, outcome: result, cjin: None, time: RecordTime::At(_), reason: None }]
                    if found == id && result == outcome), "unexpected results for {test}/{key}");
        }
    });
}

#[test]
fn kept_ids_stand_beside_a_later_replace() {
    both(|db| {
        let a = db.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[]).unwrap();
        let b = db.save_runs_replacing(&[run("k", "fail", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &a).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k".into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![a[0].clone(), b[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "the kept result must stand beside the later replacement");
    });
}

#[test]
fn skip_forgets_older_pass_keeps_failure() {
    both(|db| {
        let old = db.save_runs(&[run("k", "pass", &[]), run("k", "fail", &[])]).unwrap();
        let s = db.save_runs_replacing(&[run("k", SKIPPED, &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[]).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k".into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![old[1].clone(), s[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "the skip must replace the pass but retain the failure");
    });
}

#[test]
fn replacement_forgetting_uses_runner_kind() {
    for (name, configured_save, expected_outcome, keeps_failure) in [
        ("swift kind", true, "skipped", true),
        ("undeclared", false, "error", false),
    ] {
        both_kinds(|plain, configured| {
            let old = plain.save_runs(&[SavedRun { test: "sw:a", ..run("k", "fail", &[]) }]).unwrap();
            let store = if configured_save { configured } else { plain };
            let saved = store.save_runs_replacing(
                &[SavedRun { test: "sw:a", output: "the test was skipped when run, so it proves nothing", ..run("k", "error", &[]) }],
                "swift-run", "", &[], &[("sw:a".into(), vec!["k".into()])], &[],
            ).unwrap();
            let observations = plain.observations_of(&["sw:a".into()]).unwrap();
            let rows = read(&observations[&("sw:a".into(), "k".into())]);
            assert_eq!(rows.iter().any(|row| row.id == old[0]), keeps_failure, "{name}");
            assert_eq!(rows.len(), if keeps_failure { 2 } else { 1 }, "{name}");
            assert!(rows.iter().any(|row| row.id == saved[0] && row.outcome == expected_outcome), "{name}");
        });
    }
}

#[test]
fn skip_on_one_key_keeps_its_failure_when_another_key_passes() {
    both(|db| {
        let old = db.save_runs(&[run("k1", "fail", &[])]).unwrap();
        let saved = db.save_runs_replacing(
            &[run("k1", SKIPPED, &[]), run("k2", "pass", &[])],
            "cargo", "crates/a", &[],
            &[("a".into(), vec!["k1".into(), "k2".into()])], &[],
        ).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k1".into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![old[0].clone(), saved[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "k1 must keep its old failure and new skip");
    });
}

#[test]
fn pass_on_one_key_forgets_its_failure_when_another_key_skips() {
    both(|db| {
        db.save_runs(&[run("k1", "fail", &[])]).unwrap();
        let saved = db.save_runs_replacing(
            &[run("k1", "pass", &[]), run("k2", SKIPPED, &[])],
            "cargo", "crates/a", &[],
            &[("a".into(), vec!["k1".into(), "k2".into()])], &[],
        ).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations.get(&("a".into(), "k1".into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
        let mut expected = vec![saved[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "k1 must contain only its new pass");
    });
}

#[test]
fn replaced_key_without_a_run_is_forgotten_and_unreplaced_key_stands() {
    both(|db| {
        let old = db.save_runs(&[run("k1", "fail", &[]), run("k3", "fail", &[])]).unwrap();
        let saved = db.save_runs_replacing(
            &[run("k2", SKIPPED, &[])],
            "cargo", "crates/a", &[],
            &[("a".into(), vec!["k1".into(), "k2".into()])], &[],
        ).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        for (key, mut expected) in [
            ("k1", vec![]),
            ("k2", vec![saved[0].clone()]),
            ("k3", vec![old[1].clone()]),
        ] {
            let mut actual: Vec<_> = observations.get(&("a".into(), key.into())).map(|records| read(records)).into_iter().flatten().map(|o| o.id.clone()).collect();
            actual.sort();
            expected.sort();
            assert_eq!(actual, expected, "unexpected observations for {key}");
        }
    });
}

#[test]
fn failed_save_keeps_the_old() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let old_id = db.save_run(&run("k", "fail", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse_outputs BEFORE INSERT ON outputs BEGIN SELECT RAISE(ABORT, 'replacing refused'); END;").unwrap();
    let result = db.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[]);
    assert!(matches!(&result, Err(error) if error.contains("replacing refused")),
        "replacement must fail at the output write with replacing refused, got {result:?}");
    sql.execute_batch("DROP TRIGGER refuse_outputs;").unwrap();
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let observations = db.observations_of(&["a".into()]).unwrap();
    assert_eq!(observations.len(), 1, "the failed replacement must leave only the old key");
    assert!(matches!(read(&observations[&("a".into(), "k".into())]).as_slice(),
        [Observation { id, outcome, cjin: None, time: RecordTime::At(_), reason: None }] if id == &old_id && outcome == "fail"), "the failed replacement must preserve the old fail and save nothing new");

    let mem = Memory::default();
    mem.save_run(&run("k", "fail", &[])).unwrap();
    let mem = mem.with_deadline(Deadline::new(Duration::ZERO));
    assert!(mem.start_call(&support::start(1, 1, "/work")).is_ok() && mem.hold_answered(&[], &[], &[]).is_ok());
    let mem = mem.with_deadline(Deadline::new(Deadline::DEFAULT));
    let result = mem.save_runs_replacing(&[run("k", "pass", &[])], "cargo", "crates/a", &[], &[("a".into(), vec!["k".into()])], &[]);
    assert!(result.as_ref().err().and_then(|e| Unusable::of(e)).is_some(),
        "a replacing save on an unusable memory store must refuse as unusable, got {result:?}");
}
