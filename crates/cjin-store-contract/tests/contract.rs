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
        let expected = format!("child.py:8: RuntimeError: broken\n{}\n[jin: 4497 characters cut]\n{}", "x".repeat(32_735), "x".repeat(32_768));
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(expected.as_str()));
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
                if forget { db.forget_test("a", &[key.into()], None).unwrap(); }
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
    if actual.is_ok() { mismatches.borrow_mut().push(("failed query", actual)); }
    assert_eq!(mismatches.into_inner(), vec![]);
}

#[test]
fn forget_only_selected_keys() {
    both(|db| {
        for (key, outcome) in [("k", "pass"), ("k", "error"), ("other", "fail")] {
            db.save_run(&run(key, outcome, &[])).unwrap();
        }
        assert_eq!(db.forget_test("a", &["k".into()], None).unwrap(), 2);
        let kept = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[&("a".into(), "other".into())][0].outcome, "fail");
        assert_eq!(db.registrations_of(&["a".into()]).unwrap().by_test["a"].len(), 2);
    })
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
