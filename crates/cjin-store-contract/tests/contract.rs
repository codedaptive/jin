// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::*;
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::Memory;
mod support;
use support::{both, both_kinds, read, run};
#[test]
fn an_undecodable_row_makes_only_its_own_key_missing() {
    for (case, reason) in [
        ("outcome blob", "unreadable outcome"),
        ("unknown word", "unknown outcome"),
        ("tools not json", "unreadable tools"),
        ("dangling set", "no version set"),
        ("runner set tools not json", "unreadable tools"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let first = db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
        let second = db.save_run(&run("k1", "fail", &[]), &[]).unwrap();
        let other = db.save_run(&run("k2", "pass", &[]), &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE id=?1", [&first]).unwrap(), 1, "{case}");
        assert_eq!(sql.execute("UPDATE observations SET time=20 WHERE id=?1", [&second]).unwrap(), 1, "{case}");
        let k3_id = match case {
            "outcome blob" => {
                let id = db.save_run(&run("k3", "pass", &[]), &[]).unwrap();
                assert_eq!(sql.execute("UPDATE observations SET outcome=X'00ff' WHERE id=?1", [&id]).unwrap(), 1, "{case}");
                id
            }
            "unknown word" => db.save_run(&run("k3", "bogus", &[]), &[]).unwrap(),
            "tools not json" | "dangling set" => {
                let id = db.save_runs_made_with(
                    &[run("k3", "pass", &[])], "cargo", "", &[("cjin".into(), "cjin 2.0.15 (0123456789ab)".into())], &[],
                ).unwrap().pop().unwrap();
                assert_eq!(sql.execute("UPDATE version_sets SET runner='' WHERE runner='cargo'", []).unwrap(), 1, "{case}");
                let damage = if case == "tools not json" {
                    "UPDATE version_sets SET tools='not json' WHERE runner=''"
                } else {
                    "DELETE FROM version_sets"
                };
                assert_eq!(sql.execute(damage, []).unwrap(), 1, "{case}");
                id
            }
            "runner set tools not json" => {
                let id = db.save_runs_made_with(
                    &[run("k3", "pass", &[])], "cargo", ".", &[("rustc".into(), "1".into())], &[],
                ).unwrap().pop().unwrap();
                assert_eq!(sql.execute("UPDATE version_sets SET tools='not json' WHERE runner='cargo'", []).unwrap(), 1, "{case}");
                id
            }
            _ => unreachable!(),
        };
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 3, "{case}");
        let [Recorded::Damaged(record)] = &observations[&("a".into(), "k3".into())][..] else { panic!("{case}") };
        assert_eq!((record.id.clone(), record.reason.clone()), (k3_id, reason.into()), "{case}");
        let k1 = read(&observations[&("a".into(), "k1".into())]);
        assert_eq!(k1.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), [first.as_str(), second.as_str()], "{case}");
        assert_eq!(k1.iter().map(|o| o.outcome.as_str()).collect::<Vec<_>>(), ["pass", "fail"], "{case}");
        let k2 = read(&observations[&("a".into(), "k2".into())]);
        assert_eq!(k2.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), [other.as_str()], "{case}");
    }
}

#[test]
fn a_record_whose_key_cannot_be_read_makes_older_keys_missing() {
    for (case, bad_time, k2_missing, only_key) in [
        ("older key missing, newer key read", Some(20), false, false),
        ("unreadable time is newest", None, true, false),
        ("tie is not newer", Some(30), true, false),
        ("only key", Some(20), false, true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let keyed = if only_key {
            None
        } else {
            let k1 = db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
            let k2 = db.save_run(&run("k2", "pass", &[]), &[]).unwrap();
            assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE id=?1", [&k1]).unwrap(), 1, "{case}");
            assert_eq!(sql.execute("UPDATE observations SET time=30 WHERE id=?1", [&k2]).unwrap(), 1, "{case}");
            Some((k1, k2))
        };
        let bad = db.save_run(&run("k3", "pass", &[]), &[]).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=COALESCE(?1, X'00ff'), key=X'00ff' WHERE id=?2", rusqlite::params![bad_time, bad]).unwrap(), 1, "{case}");
        let observations = db.observations_of(&["a".into()]).unwrap();
        let split = |records: &[Recorded]| {
            let (readable, unread) = recorded_parts(records);
            (unread, readable)
        };
        let missing = |readable: Vec<Observation>| (vec![(bad.clone(), "unreadable key".to_string())], readable);
        let pass = |id, time| Observation { id, time: RecordTime::At(time), outcome: "pass".into(), cjin: None, reason: None, duration_ms: Some(42) };
        if let Some((k1, k2)) = keyed {
            assert!(!observations.contains_key(&("a".into(), "".into())), "{case}");
            assert_eq!(observations.len(), 2, "{case}");
            assert_eq!(split(&observations[&("a".into(), "k1".into())]), missing(vec![pass(k1, 10)]), "{case}");
            let newer = &observations[&("a".into(), "k2".into())];
            if k2_missing {
                assert_eq!(split(newer), missing(vec![pass(k2, 30)]), "{case}");
            } else {
                assert_eq!(read(newer).iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), [k2.as_str()], "{case}");
            }
        } else {
            assert!(!db.registrations_of(&["a".into()]).unwrap().unread.contains_key("a"));
            assert_eq!(observations.len(), 1, "{case}");
            assert_eq!(split(&observations[&("a".into(), "".into())]), missing(vec![]), "{case}");
        }
    }
}

#[test]
fn unsettled_among_offers_a_test_with_a_record_it_cannot_read() {
    for (case, expected) in [
        ("unreadable key", std::collections::BTreeSet::from(["a".to_string()])),
        ("bad set", std::collections::BTreeSet::from(["a".to_string()])),
        ("readable pass, good set", std::collections::BTreeSet::new()),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        db.save_run(&SavedRun { test: "b", ..run("k", "pass", &[]) }, &[]).unwrap();
        match case {
            "unreadable key" => {
                let id = db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
                assert_eq!(sql.execute("UPDATE observations SET key=X'00ff' WHERE id=?1", [&id]).unwrap(), 1, "{case}");
            }
            "bad set" | "readable pass, good set" => {
                db.save_runs_made_with(
                    &[run("k1", "pass", &[])], "cargo", "", &[("cjin".into(), "cjin 2.0.15 (0123456789ab)".into())], &[],
                ).unwrap();
                assert_eq!(sql.execute("UPDATE version_sets SET runner='' WHERE runner='cargo'", []).unwrap(), 1, "{case}");
                if case == "bad set" {
                    assert_eq!(sql.execute("UPDATE version_sets SET tools='not json' WHERE runner=''", []).unwrap(), 1, "{case}");
                }
            }
            _ => unreachable!(),
        }
        assert_eq!(db.unsettled_among(&["a".into(), "b".into()]).unwrap(), expected, "{case}");
    }
}

#[test]
fn unsettled_among_rejudges_earlier_swift_error() {
    both_kinds(|plain, configured| {
        plain.save_runs_made_with(
            &[SavedRun { test: "sw:a", output: "the test was skipped when run, so it proves nothing", ..run("earlier", "error", &[]) }],
            "swift-run", "", &[("tool".into(), "1".into())], &[],
        ).unwrap();
        for (name, store, expected) in [("swift kind", configured, false), ("undeclared", plain, true)] {
            assert_eq!(store.unsettled_among(&["sw:a".into()]).unwrap().contains("sw:a"), expected, "{name}");
        }
    });
}

#[test]
fn a_failed_observations_query_is_unusable() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    db.save_run(&run("k1", "pass", &[]), &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("DROP TABLE observations").unwrap();
    let error = db.observations_of(&["a".into()]).unwrap_err();
    assert!(Unusable::of(&error).is_some());
}

#[test]
fn concurrent_observations_survive() {
    let dir = tempfile::tempdir().unwrap();
    let memory = Memory::default();
    concurrent(|| memory.clone());
    concurrent(|| open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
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
                    client.save_run(&run("k", outcome, &[cjin_rows::Row::new("wt", "shared", "one")]), &[]).unwrap()
                })
            })
            .map(|t| t.join().unwrap())
    });
    assert_ne!(ids[0], ids[1]);
    let obs = first.observations_of(&["a".into()]).unwrap();
    let kept = read(&obs[&("a".into(), "k".into())]);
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
        let id = db.save_run(&failed, &[]).unwrap();
        db.save_run(&run("k", "pass", &[]), &[]).unwrap();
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
            ("ordinary error", "error", Some("error"), "log", false, Some(StoredOutcome::Result("error".into()))),
            ("forgotten", "forgotten", Some("error"), "log", true, None),
            ("unknown", "unknown", None, "", false, None),
        ] {
            let id = if let Some(outcome) = outcome {
                let mut saved = run(key, outcome, &[]);
                saved.output = output;
                let id = db.save_run(&saved, &[]).unwrap();
                if forget { db.forget_test("a", &[key.into()], None).unwrap(); }
                id
            } else {
                key.into()
            };
            let actual = db.observation_of(&id);
            let time = actual.as_ref().ok().and_then(|observation| observation.as_ref()).map_or(RecordTime::At(0), |observation| observation.time);
            if outcome.is_some() && matches!(&actual, Ok(Some(_))) { times.push((time, actual.clone())); }
            let expected = Ok(expected.map(|outcome| StoredObservation {
                id, test: "a".into(), key: key.into(), time, outcome, reason: None,
            }));
            if actual != expected { mismatches.borrow_mut().push((name, actual)); }
        }
        if let Some(pair) = times.windows(2).find(|pair| pair[0].0 >= pair[1].0) {
            mismatches.borrow_mut().push(("time order", pair[1].1.clone()));
        }
        let batch: Vec<_> = ["b1", "b2", "b3", "b4"].map(|key| run(key, "pass", &[])).into();
        let read: Vec<_> = db.save_runs(&batch, &[]).unwrap().iter().map(|id| db.observation_of(id)).collect();
        let batch_times: Vec<_> = read.iter().map(|r| r.as_ref().ok().and_then(Option::as_ref).map_or(RecordTime::At(0), |o| o.time)).collect();
        if batch_times.windows(2).any(|pair| pair[0] >= pair[1]) {
            mismatches.borrow_mut().push(("batch time order", read[read.len() - 1].clone()));
        }
    });
    for (name, output, configured_expected) in [
        ("swift kind", "the test was skipped when run, so it proves nothing".to_string(), StoredOutcome::Skip),
        ("cut error", format!("the test was skipped when run, so it proves nothing{}", "x".repeat(70_000)), StoredOutcome::Result("error".into())),
    ] {
        both_kinds(|plain, configured| {
            let id = plain.save_runs_made_with(
                &[SavedRun { test: "sw:a", output: &output, ..run("old-skip", "error", &[]) }],
                "swift-run", "", &[("tool".into(), "1".into())], &[],
            ).unwrap().remove(0);
            for (reader, store, expected) in [
                ("configured", configured, configured_expected.clone()),
                ("undeclared", plain, StoredOutcome::Result("error".into())),
            ] {
                assert_eq!(store.observation_of(&id).unwrap().unwrap().outcome, expected, "{name}: {reader}");
            }
        });
    }
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for (name, key, outcome, damage, expected_reason) in [
        ("damaged outcome", "bad-outcome", "error", "UPDATE observations SET outcome=X'00ff' WHERE id=?1", None),
        ("missing output", "no-output", "error", "DELETE FROM outputs WHERE id=?1", None),
        ("output not text", "bad-output", "error", "UPDATE outputs SET text=X'00ff' WHERE id=?1", None),
        ("missing pass output", "no-pass-output", "pass", "DELETE FROM outputs WHERE id=?1", Some("its output cannot be read")),
        ("pass output not text", "bad-pass-output", "pass", "UPDATE outputs SET text=X'00ff' WHERE id=?1", Some("its output cannot be decoded")),
    ] {
        let id = db.save_run(&run(key, outcome, &[]), &[]).unwrap();
        assert_eq!(sql.execute(damage, [&id]).unwrap(), 1, "{name}");
        let stored_time = sql.query_row("SELECT time FROM observations WHERE id=?1", [&id], |r| r.get::<_, i64>(0)).unwrap();
        let actual = db.observation_of(&id);
        if !matches!(&actual, Ok(Some(o)) if o.id == id && o.test == "a" && o.key == key && o.time == RecordTime::At(stored_time)
            && matches!(&o.outcome, StoredOutcome::Damaged(reason) if expected_reason.map_or(!reason.is_empty(), |expected| reason == expected))) {
            mismatches.borrow_mut().push((name, actual));
        }
    }
    let id = db.save_run(&run("healthy", "pass", &[]), &[]).unwrap();
    let actual = db.observation_of(&id);
    if !matches!(&actual, Ok(Some(o)) if matches!(&o.outcome, StoredOutcome::Result(result) if result == "pass")) {
        mismatches.borrow_mut().push(("still usable", actual));
    }
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let id = db.save_run(&run("failed-query", "pass", &[]), &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("DROP TABLE observations", []).unwrap();
    let actual = db.observation_of(&id);
    if actual.is_ok() { mismatches.borrow_mut().push(("failed query", actual)); }
    assert_eq!(mismatches.into_inner(), vec![]);
}

#[test]
fn observation_by_id_rejudges_earlier_error_outputs() {
    for (text, expected) in [
        ("the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored\n", StoredOutcome::Skip),
        ("the test was skipped when run", StoredOutcome::Result("error".into())),
        ("the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 2 ignored\n", StoredOutcome::Result("error".into())),
    ] {
        both_kinds(|plain, configured| {
            let id = plain.save_runs_made_with(
                &[SavedRun { test: "rs:a/test/target::a", output: text, ..run("earlier", "error", &[]) }],
                "cargo-run", "", &[("tool".into(), "1".into())], &[],
            ).unwrap().remove(0);
            assert_eq!(plain.observation_of(&id).unwrap().unwrap().outcome, StoredOutcome::Result("error".into()), "{text}: undeclared");
            assert_eq!(configured.observation_of(&id).unwrap().unwrap().outcome, expected, "{text}: cargo kind");
        });
    }
}

#[test]
fn observations_of_rejudges_earlier_swift_error() {
    both_kinds(|plain, configured| {
        plain.save_runs_made_with(
            &[SavedRun { test: "sw:a", output: "the test was skipped when run, so it proves nothing", ..run("earlier", "error", &[]) }],
            "swift-run", "", &[("tool".into(), "1".into())], &[],
        ).unwrap();
        for (name, store, expected) in [("swift kind", configured, "skipped"), ("undeclared", plain, "error")] {
            let seen = store.observations_of(&["sw:a".into()]).unwrap();
            assert_eq!(read(&seen[&("sw:a".into(), "earlier".into())])[0].outcome, expected, "{name}");
        }
    });
}

#[test]
fn save_runs_made_with_judges_output_by_runner_kind() {
    let swift = "the test was skipped when run, so it proves nothing";
    let cut_middle = format!("{}{swift}{}", "h".repeat(32_768), "t".repeat(32_768));
    for (name, output, test, runner, expected) in [
        ("swift", swift.to_string(), "sw:a", "swift-run", "skipped"),
        ("cargo", "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored\n".to_string(), "rs:a", "cargo-run", "skipped"),
        ("wrong kind", swift.to_string(), "rs:a", "cargo-run", "error"),
        ("skip sentence in cut middle", cut_middle, "sw:a", "swift-run", "skipped"),
    ] {
        both_kinds(|plain, configured| {
            configured.save_runs_made_with(
                &[SavedRun { test, output: &output, ..run("earlier", "error", &[]) }],
                runner, "", &[("tool".into(), "1".into())], &[],
            ).unwrap();
            let seen = plain.observations_of(&[test.into()]).unwrap();
            assert_eq!(read(&seen[&(test.into(), "earlier".into())])[0].outcome, expected, "{name}");
        });
    }
}

#[test]
fn forget_only_selected_keys() {
    both(|db| {
        for (key, outcome) in [("k", "pass"), ("k", "error"), ("other", "fail")] {
            db.save_run(&run(key, outcome, &[]), &[]).unwrap();
        }
        assert_eq!(db.forget_test("a", &["k".into()], None).unwrap(), 2);
        let kept = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(read(&kept[&("a".into(), "other".into())])[0].outcome, "fail");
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
fn a_learned_program_adds_no_registrations_and_no_observations() {
    both(|db| {
        db.learn_program("a", "bin/tool").unwrap();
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
