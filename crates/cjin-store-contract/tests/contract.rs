// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::*;
use cjin_store_db::open_store;
use store_memory::Memory;
mod support;
use support::{both, run};
#[test]
fn concurrent_observations_survive() {
    let dir = tempfile::tempdir().unwrap();
    let memory = Memory::default();
    concurrent(|| memory.clone());
    concurrent(|| open_store(dir.path(), "proof", OpenMode::Write).unwrap());
}
fn concurrent<S: Store>(connect: impl Fn() -> S + Sync) {
    let barrier = std::sync::Barrier::new(2);
    let first = connect();
    let (connect, barrier) = (&connect, &barrier);
    let ids = std::thread::scope(|scope| {
        ["pass", "fail"]
            .map(|outcome| {
                scope.spawn(move || {
                    let client = connect();
                    barrier.wait();
                    client.save_run(&run("k", outcome, &[cjin_rows::Row::new("wt", "shared", "one")])).unwrap()
                })
            })
            .map(|t| t.join().unwrap())
    });
    assert_ne!(ids[0], ids[1]);
    let obs = first.observations_of(&["a".into()]).unwrap();
    let kept = &obs[&("a".into(), "k".into())];
    assert_eq!(kept.len(), 2);
    for (id, result) in ids.iter().zip(["pass", "fail"]) {
        assert!(kept.iter().any(|o| &o.id == id && o.outcome == result));
    }
    assert_eq!(first.registrations_of(&["a".into()]).unwrap().by_test["a"].len(), 1);
    assert_eq!(first.tests_for_paths("shared", Some("one")).unwrap().len(), 1);
}

#[test]
fn failure_output_belongs_to_its_result_even_after_a_later_run() {
    both(|db| {
        let text = format!("child.py:8: RuntimeError: broken\n{}", "x".repeat(70_000));
        let mut failed = run("k", "fail", &[]);
        failed.output = &text;
        let id = db.save_run(&failed).unwrap();
        db.save_run(&run("k", "pass", &[])).unwrap();
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(text.as_str()));
        assert_eq!(db.output_for("unknown").unwrap(), None);
    });
}

#[test]
fn observation_by_id() {
    both(|db| {
        for (key, outcome, output, expected) in [
            ("pass", "pass", "log", StoredOutcome::Result("pass".into())),
            ("fail", "fail", "log", StoredOutcome::Result("fail".into())),
            ("skip", SKIPPED, "log", StoredOutcome::Skip),
            ("old-skip", "error", "the test was skipped when run", StoredOutcome::Skip),
            ("error", "error", "log", StoredOutcome::Result("error".into())),
        ] {
            let id = db.save_run(&SavedRun { output, ..run(key, outcome, &[]) }).unwrap();
            let observation = db.observation_of(&id).unwrap().unwrap();
            assert_eq!(observation.id, id, "{key}");
            assert_eq!(observation.test, "a", "{key}");
            assert_eq!(observation.key, key, "{key}");
            assert_eq!(observation.outcome, expected, "{key}");
        }
        assert_eq!(db.observation_of("unknown"), Ok(None));
        let earlier = db.save_run(&run("earlier", "pass", &[])).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(3));
        let later = db.save_run(&run("later", "pass", &[])).unwrap();
        assert!(db.observation_of(&later).unwrap().unwrap().time > db.observation_of(&earlier).unwrap().unwrap().time);
    });
}

#[test]
fn forget_only_selected_keys() {
    both(|db| {
        for (key, outcome) in [("k", "pass"), ("k", "error"), ("other", "fail")] {
            db.save_run(&run(key, outcome, &[])).unwrap();
        }
        assert_eq!(db.forget_test("a", &["k".into()]).unwrap(), 2);
        let kept = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[&("a".into(), "other".into())][0].outcome, "fail");
        assert_eq!(db.registrations_of(&["a".into()]).unwrap().by_test["a"].len(), 2);
    })
}
#[test]
fn replaced_in_one_write() {
    both(|db| {
        db.save_runs(&[run("k", "fail", &[]), run("k", "pass", &[])]).unwrap();
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])]);
        assert!(result.is_ok(), "replacement failed: {result:?}");
        let ids = result.unwrap();
        assert_eq!(ids.len(), 1);
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 1);
        let kept = &observations[&("a".into(), "k".into())];
        assert_eq!(kept.iter().map(|o| &o.id).collect::<Vec<_>>(), vec![&ids[0]]);
    });
}

#[test]
fn other_code_untouched() {
    both(|db| {
        let old = db.save_runs(&[
            run("k", "fail", &[]),
            run("other", "pass", &[]),
            SavedRun { test: "b", ..run("k", "fail", &[]) },
        ]).unwrap();
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])]);
        assert!(result.is_ok(), "replacement failed: {result:?}");
        let ids = result.unwrap();
        assert_eq!(ids.len(), 1);
        let observations = db.observations_of(&["a".into(), "b".into()]).unwrap();
        assert_eq!(observations.len(), 3);
        for (test, key, id) in [("a", "k", &ids[0]), ("a", "other", &old[1]), ("b", "k", &old[2])] {
            let kept = &observations[&(test.into(), key.into())];
            assert_eq!(kept.iter().map(|o| &o.id).collect::<Vec<_>>(), vec![id], "{test}/{key}");
        }
    });
}

#[test]
fn failed_save_keeps_the_old() {
    for (trigger, message) in [
        ("CREATE TRIGGER refuse BEFORE INSERT ON outputs BEGIN SELECT RAISE(ABORT, 'refused output'); END;", "refused output"),
        ("CREATE TRIGGER refuse BEFORE UPDATE ON observations BEGIN SELECT RAISE(ABORT, 'refused forget'); END;", "refused forget"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
        let mut old = db.save_runs(&[run("k", "fail", &[]), run("k", "pass", &[])]).unwrap();
        let sql = rusqlite::Connection::open(cjin_store_db::store_path(dir.path(), "proof")).unwrap();
        sql.execute_batch(trigger).unwrap();
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])]);
        assert!(result.as_ref().err().is_some_and(|error| error.contains(message)), "{message}: {result:?}");
        drop(db);
        let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 1, "{message}");
        let mut kept: Vec<_> = observations[&("a".into(), "k".into())].iter().map(|o| o.id.clone()).collect();
        old.sort();
        kept.sort();
        assert_eq!(kept, old, "{message}");
    }
    let mem = Memory::default().with_deadline(Deadline::new(std::time::Duration::ZERO));
    mem.save_runs(&[run("k", "fail", &[])]).unwrap();
    let mem = mem.with_deadline(Deadline::new(Deadline::DEFAULT));
    let result = mem.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])]);
    assert!(result.as_ref().err().and_then(|error| Unusable::of(error)).is_some(), "memory: {result:?}");
}

#[test]
fn only_a_new_attempt_changes_a_tests_fault_or_retires_its_finding() {
    both(|db| {
        let first: Faults = [("a".into(), "missing".into()), ("b".into(), "lost".into())].into();
        let next = [("a".into(), "unseen".into())].into();
        assert!(db.update_faults(&[], &first).unwrap().is_empty());
        for id in ["a", "b"] {
            db.save_feedback(REPEATED_FAULT, &[id.into()], id).unwrap();
        }
        assert_eq!(db.update_faults(&["c"], &next).unwrap(), [("a".to_string(), "missing".to_string())].into());
        assert_eq!(db.findings().unwrap(), [(REPEATED_FAULT.into(), "b".into())]);
        let previous = db.update_faults(&["a", "b"], &Faults::new()).unwrap();
        assert_eq!(previous["b"], "lost");
        assert_eq!(previous["a"], "unseen");
        assert!(db.update_faults(&[], &first).unwrap().is_empty());
        let named = ["a".to_string(), "b".into(), "c".into()];
        assert!(db.registrations_of(&named).unwrap().by_test.is_empty());
        assert!(db.observations_of(&named).unwrap().is_empty());
        assert!(db.findings().unwrap().is_empty());
    });
}

#[test]
fn build_reads_belong_to_one_unit_and_artifact_and_replace_as_a_set() {
    both(|db| {
        let rows = [cjin_rows::Row::new("wt", "data", "first")];
        db.save_build_reads("bin", "bytes", &rows).unwrap();
        assert_eq!(db.build_reads("bin", "bytes").unwrap().unwrap(), rows);
        assert_eq!(db.build_reads("test", "bytes").unwrap(), None);
        assert_eq!(db.build_reads("bin", "other").unwrap(), None);
        db.save_build_reads("bin", "bytes", &[]).unwrap();
        assert_eq!(db.build_reads("bin", "bytes").unwrap(), Some(vec![]));
    });
}

#[test]
fn learned_programs_are_per_test_and_never_count_as_proof() {
    both(|db| {
        for program in ["bin/tool", "example/tool", "bin/tool"] {
            db.learn_program("a", program).unwrap();
        }
        assert_eq!(db.programs("a").unwrap(), ["bin/tool".into(), "example/tool".into()].into());
        assert!(db.programs("b").unwrap().is_empty());
        let named = ["a".to_string(), "b".into()];
        assert!(db.registrations_of(&named).unwrap().by_test.is_empty() && db.observations_of(&named).unwrap().is_empty());
    });
}

#[test]
fn a_pending_diagnosis_is_replaceable_and_never_counts_as_evidence() {
    both(|db| {
        let rows = vec![cjin_rows::Row::new("wt", "data", "after")];
        db.save_pending("a", "child", &[]).unwrap();
        db.save_pending("b", "other", &[]).unwrap();
        db.save_pending("a", "edited", &rows).unwrap();
        let named = ["a".to_string(), "b".into()];
        assert_eq!(db.pending_of(&named).unwrap()["a"], ("edited".into(), rows));
        assert_eq!(db.pending_of(&["b".into()]).unwrap().len(), 1);
        assert_eq!(db.findings().unwrap().len(), 2);
        assert!(db.observations_of(&named).unwrap().is_empty());
        assert!(db.registrations_of(&named).unwrap().by_test.is_empty());
        db.clear_pending(&["a"]).unwrap();
        assert_eq!(db.pending_of(&named).unwrap().len(), 1);
        assert_eq!(db.findings().unwrap(), [("pending".into(), "other".into())]);
    });
}
