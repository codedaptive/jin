// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::*;
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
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
        let stored = format!("{}\n[jin: 4497 characters cut]\n{}", &text[..32768], &text[text.len() - 32768..]);
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(stored.as_str()));
        assert_eq!(db.output_for("unknown").unwrap(), None);
    });
}

#[test]
fn observation_by_id() {
    let mismatches = std::cell::RefCell::new(Vec::new());
    both(|db| {
        let mut times = Vec::new();
        for (name, key, outcome, output, forget, expected) in [
            ("result pass", "pass", Some("pass"), "", false, Some(StoredOutcome::Result("pass".into()))),
            ("result fail", "fail", Some("fail"), "log", false, Some(StoredOutcome::Result("fail".into()))),
            ("skip", "skip", Some(SKIPPED), "log", false, Some(StoredOutcome::Skip)),
            ("old-form skip", "old-skip", Some("error"), "the test was skipped when run", false, Some(StoredOutcome::Skip)),
            ("ordinary error", "error", Some("error"), "log", false, Some(StoredOutcome::Result("error".into()))),
            ("forgotten", "forgotten", Some("error"), "log", true, Some(StoredOutcome::Result("error".into()))),
            ("unknown", "unknown", None, "", false, None),
        ] {
            let id = if let Some(outcome) = outcome {
                let mut saved = run(key, outcome, &[]);
                saved.output = output;
                let id = db.save_run(&saved).unwrap();
                if forget { db.forget_test("a", &[key.into()]).unwrap(); }
                id
            } else {
                key.into()
            };
            let actual = db.observation_of(&id);
            let time = actual.as_ref().ok().and_then(|observation| observation.as_ref()).map_or(0, |observation| observation.time);
            if outcome.is_some() && matches!(&actual, Ok(Some(_))) { times.push((time, actual.clone())); }
            let expected = Ok(expected.map(|outcome| StoredObservation {
                id, test: "a".into(), key: key.into(), time, outcome,
            }));
            if actual != expected { mismatches.borrow_mut().push((name, actual)); }
        }
        if let Some(pair) = times.windows(2).find(|pair| pair[0].0 >= pair[1].0) {
            mismatches.borrow_mut().push(("time order", pair[1].1.clone()));
        }
        let batch: Vec<_> = ["b1", "b2", "b3", "b4"].map(|key| run(key, "pass", &[])).into();
        let read: Vec<_> = db.save_runs(&batch).unwrap().iter().map(|id| db.observation_of(id)).collect();
        let batch_times: Vec<_> = read.iter().map(|r| r.as_ref().ok().and_then(Option::as_ref).map_or(0, |o| o.time)).collect();
        if batch_times.windows(2).any(|pair| pair[0] >= pair[1]) {
            mismatches.borrow_mut().push(("batch time order", read[read.len() - 1].clone()));
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for (name, key, damage) in [
        ("damaged outcome", "bad-outcome", "UPDATE observations SET outcome=X'00ff' WHERE id=?1"),
        ("missing output", "no-output", "DELETE FROM outputs WHERE id=?1"),
        ("output not text", "bad-output", "UPDATE outputs SET text=X'00ff' WHERE id=?1"),
    ] {
        let id = db.save_run(&run(key, "error", &[])).unwrap();
        assert_eq!(sql.execute(damage, [&id]).unwrap(), 1);
        let stored_time = sql.query_row("SELECT time FROM observations WHERE id=?1", [&id], |r| r.get::<_, i64>(0)).unwrap();
        let actual = db.observation_of(&id);
        if !matches!(&actual, Ok(Some(o)) if o.id == id && o.test == "a" && o.key == key && o.time == stored_time
            && matches!(&o.outcome, StoredOutcome::Damaged(reason) if !reason.is_empty())) {
            mismatches.borrow_mut().push((name, actual));
        }
    }
    let id = db.save_run(&run("healthy", "pass", &[])).unwrap();
    let actual = db.observation_of(&id);
    if !matches!(&actual, Ok(Some(o)) if matches!(&o.outcome, StoredOutcome::Result(result) if result == "pass")) {
        mismatches.borrow_mut().push(("still usable", actual));
    }
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let id = db.save_run(&run("failed-query", "pass", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("DROP TABLE observations", []).unwrap();
    let actual = db.observation_of(&id);
    if !actual.is_err() { mismatches.borrow_mut().push(("failed query", actual)); }
    assert_eq!(mismatches.into_inner(), vec![]);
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
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]);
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
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]);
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
fn two_saves_in_one_call_both_stand() {
    both(|db| {
        let a = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]).unwrap();
        let b = db.save_runs_replacing(&[run("k", "fail", &[])], &[("a".into(), vec!["k".into()])], &a).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations[&("a".into(), "k".into())].iter().map(|o| o.id.clone()).collect();
        let mut expected = vec![a[0].clone(), b[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected);
    });
}

#[test]
fn skip_forgets_older_pass_keeps_failure() {
    both(|db| {
        let old = db.save_runs(&[run("k", "pass", &[]), run("k", "fail", &[])]).unwrap();
        let s = db.save_runs_replacing(&[run("k", SKIPPED, &[])], &[("a".into(), vec!["k".into()])], &[]).unwrap();
        let observations = db.observations_of(&["a".into()]).unwrap();
        let mut actual: Vec<_> = observations[&("a".into(), "k".into())].iter().map(|o| o.id.clone()).collect();
        let mut expected = vec![old[1].clone(), s[0].clone()];
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected);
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
        let result = db.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]);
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
    let result = mem.save_runs_replacing(&[run("k", "pass", &[])], &[("a".into(), vec!["k".into()])], &[]);
    assert!(result.as_ref().err().and_then(|error| Unusable::of(error)).is_some(), "memory: {result:?}");
}

#[test]
fn forget_passes_keeps_failures() {
    both(|db| {
        let ids = db.save_runs(&[
            run("k", "pass", &[]), run("k", "fail", &[]), run("k", "error", &[]), run("j", "pass", &[]),
        ]).unwrap();
        assert_eq!(db.forget_passes(&[("a".into(), vec!["k".into()])]), Ok(1));
        assert_eq!(db.forget_passes(&[("a".into(), vec!["k".into()])]), Ok(0));
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 2);
        let mut kept: Vec<_> = observations[&("a".into(), "k".into())].iter().map(|o| o.id.clone()).collect();
        let mut expected = vec![ids[1].clone(), ids[2].clone()];
        kept.sort();
        expected.sort();
        assert_eq!(kept, expected);
        assert_eq!(observations[&("a".into(), "j".into())].iter().map(|o| &o.id).collect::<Vec<_>>(), vec![&ids[3]]);
    });
}

#[test]
fn forget_passes_other_tests_untouched() {
    both(|db| {
        let ids = db.save_runs(&[run("k", "pass", &[]), SavedRun { test: "b", ..run("k", "pass", &[]) }]).unwrap();
        assert_eq!(db.forget_passes(&[("a".into(), vec!["k".into()])]), Ok(1));
        let observations = db.observations_of(&["a".into(), "b".into()]).unwrap();
        assert!(!observations.contains_key(&("a".into(), "k".into())));
        assert_eq!(observations[&("b".into(), "k".into())].iter().map(|o| &o.id).collect::<Vec<_>>(), vec![&ids[1]]);
    });
}

#[test]
fn failed_forget_keeps_all() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let ids = db.save_runs(&[run("k", "pass", &[]), SavedRun { test: "b", ..run("k", "pass", &[]) }]).unwrap();
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse BEFORE UPDATE ON observations WHEN OLD.test = 'b' BEGIN SELECT RAISE(ABORT, 'refused forget'); END;").unwrap();
    let result = db.forget_passes(&[("a".into(), vec!["k".into()]), ("b".into(), vec!["k".into()])]);
    assert!(result.as_ref().err().is_some_and(|error| error.contains("refused forget")), "{result:?}");
    drop(db);
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let observations = db.observations_of(&["a".into(), "b".into()]).unwrap();
    for (test, id) in [("a", &ids[0]), ("b", &ids[1])] {
        assert_eq!(observations[&(test.into(), "k".into())].iter().map(|o| &o.id).collect::<Vec<_>>(), vec![id]);
    }

    let mem = Memory::default().with_deadline(Deadline::new(std::time::Duration::ZERO));
    mem.save_runs(&[run("k", "pass", &[])]).unwrap();
    let mem = mem.with_deadline(Deadline::new(Deadline::DEFAULT));
    let error = mem.forget_passes(&[("a".into(), vec!["k".into()])]).unwrap_err();
    let unusable = Unusable::of(&error);
    assert!(unusable.is_some(), "memory: {error}");
    let following = mem.observations_of(&["a".into()]).unwrap_err();
    assert_eq!(unusable, Unusable::of(&following));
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
