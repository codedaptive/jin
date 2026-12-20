// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::*;
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::Memory;
mod support;
use support::{both, read, run};
#[test]
fn an_undecodable_row_makes_only_its_own_key_missing() {
    for (case, reason) in [
        ("outcome blob", "unreadable outcome"),
        ("unknown word", "unknown outcome"),
        ("tools not json", "unreadable tools"),
        ("dangling set", "no version set"),
        ("runner set tools not json", "unreadable tools"),
        ("runner '' set with no cjin pair", "no cjin pair"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
        let first = db.save_run(&run("k1", "pass", &[])).unwrap();
        let second = db.save_run(&run("k1", "fail", &[])).unwrap();
        let other = db.save_run(&run("k2", "pass", &[])).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE id=?1", [&first]).unwrap(), 1, "{case}");
        assert_eq!(sql.execute("UPDATE observations SET time=20 WHERE id=?1", [&second]).unwrap(), 1, "{case}");
        let bad = match case {
            "outcome blob" => {
                let id = db.save_run(&run("k3", "pass", &[])).unwrap();
                assert_eq!(sql.execute("UPDATE observations SET outcome=X'00ff' WHERE id=?1", [&id]).unwrap(), 1, "{case}");
                id
            }
            "unknown word" => db.save_run(&run("k3", "bogus", &[])).unwrap(),
            "tools not json" | "dangling set" => {
                let id = db.save_runs_made_with(
                    &[run("k3", "pass", &[])], "", &[("cjin".into(), "cjin 2.0.15 (0123456789ab)".into())],
                ).unwrap()[0].clone();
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
                    &[run("k3", "pass", &[])], "cargo", &[("rustc".into(), "1".into())],
                ).unwrap()[0].clone();
                assert_eq!(sql.execute("UPDATE version_sets SET tools='not json' WHERE runner='cargo'", []).unwrap(), 1, "{case}");
                id
            }
            "runner '' set with no cjin pair" => db.save_runs_made_with(
                &[run("k3", "pass", &[])], "", &[("rustc".into(), "1".into())],
            ).unwrap()[0].clone(),
            _ => unreachable!(),
        };
        let observations = db.observations_of(&["a".into()]).unwrap();
        assert_eq!(observations.len(), 3, "{case}");
        assert!(matches!(&observations[&("a".into(), "k3".into())], Observed::Missing(text) if text.contains(&bad) && text.contains(reason)), "{case}");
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
        let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let k2 = if only_key {
            None
        } else {
            let k1 = db.save_run(&run("k1", "pass", &[])).unwrap();
            let k2 = db.save_run(&run("k2", "pass", &[])).unwrap();
            assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE id=?1", [&k1]).unwrap(), 1, "{case}");
            assert_eq!(sql.execute("UPDATE observations SET time=30 WHERE id=?1", [&k2]).unwrap(), 1, "{case}");
            Some(k2)
        };
        let bad = db.save_run(&run("k3", "pass", &[])).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=COALESCE(?1, X'00ff'), key=X'00ff' WHERE id=?2", rusqlite::params![bad_time, bad]).unwrap(), 1, "{case}");
        let observations = db.observations_of(&["a".into()]).unwrap();
        if let Some(k2) = k2 {
            assert!(!observations.contains_key(&("a".into(), "".into())), "{case}");
            assert_eq!(observations.len(), 2, "{case}");
            assert!(matches!(&observations[&("a".into(), "k1".into())], Observed::Missing(_)), "{case}");
            let newer = &observations[&("a".into(), "k2".into())];
            if k2_missing {
                assert!(matches!(newer, Observed::Missing(_)), "{case}");
            } else {
                assert_eq!(read(newer).iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), [k2.as_str()], "{case}");
            }
        } else {
            assert_eq!(observations.len(), 1, "{case}");
            assert!(matches!(&observations[&("a".into(), "".into())], Observed::Missing(text) if text.contains("unreadable key") && text.contains(&bad)), "{case}");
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
        let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        db.save_run(&SavedRun { test: "b", ..run("k", "pass", &[]) }).unwrap();
        match case {
            "unreadable key" => {
                let id = db.save_run(&run("k1", "pass", &[])).unwrap();
                assert_eq!(sql.execute("UPDATE observations SET key=X'00ff' WHERE id=?1", [&id]).unwrap(), 1, "{case}");
            }
            "bad set" | "readable pass, good set" => {
                db.save_runs_made_with(
                    &[run("k1", "pass", &[])], "", &[("cjin".into(), "cjin 2.0.15 (0123456789ab)".into())],
                ).unwrap();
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
fn a_failed_observations_query_is_unusable() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    db.save_run(&run("k1", "pass", &[])).unwrap();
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
        let id = db.save_run(&failed).unwrap();
        db.save_run(&run("k", "pass", &[])).unwrap();
        assert_eq!(db.output_for(&id).unwrap().as_deref(), Some(text.as_str()));
        assert_eq!(db.output_for("unknown").unwrap(), None);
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
