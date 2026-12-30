// codechi:test rit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::{finish::exit_code, Report};
use cjin_rows::{Row, WT};
use cjin_runner::{Ending, RunError, RunFault, TestRun, Unkept};
use cjin_store::{Observations, RegistrationIndex};
use std::time::{Instant, UNIX_EPOCH};
use store_memory::Memory;

#[path = "support/newest_read.rs"]
mod newest_read;
use newest_read::newest_read;
#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

fn pending(message: &str, tracer_fault: bool, changed: bool) -> RunError {
    RunError::from(Ending::Pending {
        message: message.into(),
        fault: (!changed).then(|| message.into()),
        tracer_fault,
        unkept: changed.then(|| Unkept::Changed("x".into())), retry_on_change: None,
        reads: Vec::new(),
    })
}

fn fixture(errors: &[(&str, RunError)], expected: &[&str], calls: &[&str], exit: i32) -> Report {
    let store = Memory::default();
    let mut report = Report::default();
    let mut launch = Launch::default();
    let launched = std::sync::Mutex::new(Vec::new());
    let cases: Vec<_> = ["first"]
        .into_iter()
        .chain(errors.iter().map(|e| e.0))
        .chain(["last"])
        .map(|id| {
            let case = TestCase {
                id: id.into(),
                runner: "p".into(),
                kind: TestKind::Pytest { node: id.into() },
            };
            (case, vec!["new test".into()])
        })
        .collect();
    launch.files = files_of(&cases);
    let result = launch.run(
        &store,
        &store,
        "host",
        &cases,
        &mut report,
        1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None),
        |unit| {
            let case = unit[0];
            launched.lock().unwrap().push(case.id.clone());
            if let Some((_, error)) = errors.iter().find(|(id, _)| *id == case.id) {
                return Err(error.clone());
            }
            Ok(vec![TestRun {
                started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
                reason: None, input_gap: 0,
                outcome: "pass".into(),
                why: String::new(),
                output: String::new(),
                duration_ms: Some(20), file_duration_ms: None,
                leftovers: vec![],
                rows: vec![Row::new(WT, &case.id, "h")],
                group: None,
                untracked: Vec::new(), fault: None,
            }])
        },
    );
    assert_eq!(launched.into_inner().unwrap(), calls);
    for (test, error) in errors {
        if let Ending::Pending { fault, .. } = &error.ending {
            assert_eq!(launch.faults.get(*test), fault.as_ref());
        }
    }
    match result {
        Ok(()) => assert_eq!(exit_code(&report), exit),
        Err(e) => assert_eq!(e, RunFault::Failed("4:startup failed".into())),
    }
    let ids: Vec<String> = cases.iter().map(|(case, _)| case.id.clone()).collect();
    let index = store.registrations_of(&ids).unwrap().latest_key;
    let observations = store.observations_of(&ids).unwrap();
    assert_eq!((index.len(), observations.len()), (expected.len(), expected.len()));
    for id in expected {
        let cjin_store::Newest::Usable(key) = &index[*id] else { panic!("{id}: newest unusable") };
        assert_eq!(newest_read(id, &observations[&(id.to_string(), key.clone())]).outcome, "pass");
    }
    assert_eq!(report.ran.len(), expected.len());
    assert_eq!(report.remaining, cases.len() - expected.len());
    for (case, why) in &report.pending {
        assert!(!index.contains_key(&case.id));
        if !report.findings.iter().any(|line| line.starts_with(&case.id)) {
            assert_eq!(why, &["new test"]);
        }
    }
    report
}
#[test]
fn pending_tests_report_each_diagnosis_once_and_allow_later_launches() {
    let lost = ("a", pending("a lost", true, false));
    let unseen = ("b", pending("b unseen", false, false));
    for (errors, findings, exit) in [
        (vec![("lost", pending("ReadLost", true, false))], vec!["ReadLost"], 5),
        (vec![("lost", pending("NotInjected", true, false))], vec!["NotInjected"], 5),
        (vec![("unseen", pending("reader (NotInjected)", false, false))], vec!["reader (NotInjected)"], 5),
        (vec![("edit", pending("target-t2/debug changed", false, true))], vec!["x changed while edit ran; tests left: edit (1)."], 5),
        (vec![lost.clone(), unseen.clone()], vec!["a lost", "b unseen"], 5),
        (vec![unseen, lost], vec!["b unseen", "a lost"], 5),
        (vec![("one", pending("edited", false, true)), ("two", pending("edited", false, true))], vec!["x changed while one ran; tests left: one (1).", "x changed while two ran; tests left: two (1)."], 5),
    ] {
        let ids: Vec<_> = errors.iter().map(|(id, _)| *id).collect();
        let calls = [&["first"][..], &ids, &["last"]].concat();
        let report = fixture(&errors, &["first", "last"], &calls, exit);
        assert_eq!(report.refusal, None);
        assert_eq!(report.findings, findings);
        assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ids);
        for (_, why) in report.pending {
            assert_eq!(why, ["new test"]);
        }
    }
}
#[test]
fn a_run_during_which_a_file_changed_is_pending_and_the_next_call_runs_it_again_and_keeps_that_result() {
    let store = Memory::default();
    let case = TestCase { id: "edit".into(), runner: "p".into(), kind: TestKind::Pytest { node: "edit".into() } };
    let cases = [(case, vec!["new test".to_string()])];
    let mut first = Report::default();
    let mut launch = Launch::default();
    launch.files = files_of(&cases);
    launch.run(&store, &store, "host", &cases, &mut first, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |_| Err(pending("x changed while edit ran", false, true))).unwrap();
    assert_eq!(exit_code(&first), 5);
    assert_eq!(first.refusal, None);
    assert_eq!(first.findings, ["x changed while edit ran; tests left: edit (1)."]);
    assert_eq!(first.pending.len(), 1);
    let ids = ["edit".to_string()];
    assert!(store.registrations_of(&ids).unwrap().latest_key.is_empty());
    let mut second = Report::default();
    let mut launch = Launch::default();
    launch.files = files_of(&cases);
    launch.run(&store, &store, "host", &cases, &mut second, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |_| Ok(vec![TestRun {
        started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
        leftovers: vec![], rows: vec![Row::new(WT, "x", "after")], group: None,
        untracked: Vec::new(), fault: None,
    }])).unwrap();
    assert_eq!(exit_code(&second), 0);
    assert!(second.pending.is_empty());
    let index = store.registrations_of(&ids).unwrap().latest_key;
    let cjin_store::Newest::Usable(key) = &index["edit"] else { panic!("edit: newest unusable") };
    let observations = store.observations_of(&ids).unwrap();
    assert_eq!(newest_read("edit", &observations[&("edit".to_string(), key.clone())]).outcome, "pass");
}

#[test]
fn each_launch_saves_caller_env_without_reporting_values_or_digests() {
    use cjin_rows::{env_digest, ENV, UNSET};
    use cjin_store::{caller_env, CallerEnvValue};

    let store = Memory::default();
    let ids = ["env".to_string()];
    let case = TestCase { id: ids[0].clone(), runner: "p".into(), kind: TestKind::Pytest { node: "env".into() } };
    let cases = [(case, vec!["new test".into()])];
    let value = env_digest(Some(b"value"));
    let changed = env_digest(Some(b"changed"));
    let empty = env_digest(Some(b""));
    let unset = env_digest(None);
    assert_eq!(unset, UNSET);
    for set in [&value, &changed] {
        let mut report = Report::default();
        Launch { files: files_of(&cases), ..Launch::default() }.run(&store, &store, "host", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |_| Ok(vec![TestRun {
            started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
            leftovers: vec![], group: None, untracked: Vec::new(), fault: None,
            rows: vec![Row::new(ENV, "SET", set), Row::new(ENV, "UNSET", &unset), Row::new(ENV, "EMPTY", &empty)],
        }])).unwrap();
        let index = store.registrations_of(&ids).unwrap().latest_key;
        let cjin_store::Newest::Usable(key) = &index["env"] else { panic!("env: newest unusable") };
        let env = caller_env(&store.rows_of("env", key).unwrap());
        assert_eq!(env["SET"], CallerEnvValue::Digest(set.clone()));
        assert_eq!(env["UNSET"], CallerEnvValue::Unset);
        assert_eq!(env["EMPTY"], CallerEnvValue::Digest(empty.clone()));
        assert_ne!(env["UNSET"], env["EMPTY"]);
        assert_eq!(report.ran.len(), 1);
        for text in report.findings.iter().chain(&report.refusal).chain([&report.ran[0].output]) {
            for secret in ["value", "changed", &value, &changed, &empty] {
                assert!(!text.contains(secret), "caller environment leaked into report");
            }
        }
    }
}

#[test]
fn a_global_fault_stops_immediately() {
    let error = RunError::from(Ending::Fatal("4:startup failed".into()));
    fixture(&[("start", error)], &["first"], &["first", "start"], 4);
}

#[test]
fn a_learned_program_is_rebuilt_and_its_test_run_again_in_the_same_invocation() {
    use cjin_store::BuildReads;
    let db = Memory::default();
    let mut report = Report::default();
    let calls = std::sync::Mutex::new(0);
    let case = TestCase { id: "new".into(), runner: "p".into(), kind: TestKind::Pytest { node: "new".into() } };
    let cases = [(case, vec!["new test".into()])];
    Launch { files: files_of(&cases), ..Launch::default() }.run(&db, &db, "host", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |_| {
        let mut calls = calls.lock().unwrap();
        *calls += 1;
        if *calls == 1 {
            return Err(RunError::from(Ending::Learned(vec!["app/bin/tool".into()])));
        }
        Ok(vec![TestRun {
            started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
            leftovers: vec![], rows: vec![Row::new(WT, "new", "h")], group: None, untracked: Vec::new(), fault: None }])
    }).unwrap();
    assert_eq!(*calls.lock().unwrap(), 2);
    assert_eq!(db.programs("new").unwrap(), ["app/bin/tool".into()].into());
    assert_eq!(report.ran.len(), 1, "{}", report.text());
    assert!(report.pending.is_empty(), "{}", report.text());
    assert_eq!(exit_code(&report), 0, "an unbounded proof asked to be repeated: {}", report.text());
}

#[test]
fn a_test_that_starts_a_new_program_every_run_is_left_pending_with_a_finding() {
    let failure = RunError::from(Ending::Learned(vec!["tool".into()]));
    let report = fixture(&[("new", failure)], &["first", "last"], &["first", "new", "new", "new", "new", "new", "last"], 5);
    let message = "new: each of its runs started a program Jin had not seen (tool), even after rebuilding it under the tracer and running the test again; its reads cannot be told. Make the test start the programs it builds the same way on every run.";
    assert_eq!(report.refusal, None);
    assert_eq!(report.findings, [message]);
    assert_eq!(report.pending.len(), 1);
    assert_eq!(report.pending[0].0.id, "new");
    assert_eq!(report.pending[0].1, [message]);
}

#[test]
fn unreported_single_test_is_an_error() {
    let rows = [
        ("unknown", Err(RunError::unknown("new")), vec!["first", "new", "last"]),
        ("partial_one_none", Err(RunError::from(Ending::Partial).with_kept(vec![None])), vec!["first", "new", "new", "last"]),
        ("empty_ok", Ok(vec![]), vec!["first", "new", "last"]),
        ("partial_empty", Err(RunError::from(Ending::Partial).with_kept(vec![])), vec!["first", "new", "last"]),
        ("partial_two_none", Err(RunError::from(Ending::Partial).with_kept(vec![None, None])), vec!["first", "new", "last"]),
    ];
    let mut failed = Vec::new();
    for (label, response, expected_calls) in rows {
        let result = std::thread::spawn(move || {
            let store = Memory::default();
            let mut report = Report::default();
            let mut launch = Launch::default();
            let calls = std::sync::Mutex::new(Vec::new());
            let before_return = std::sync::Mutex::new(None);
            let cases: Vec<_> = ["first", "new", "last"].into_iter().map(|id| {
                (TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } }, vec!["new test".into()])
            }).collect();
            launch.files = files_of(&cases);
            let result = launch.run(&store, &store, "host", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
                let id = &unit[0].id;
                calls.lock().unwrap().push(id.clone());
                if id == "new" {
                    let response = response.clone();
                    *before_return.lock().unwrap() = Some(Instant::now());
                    return response;
                }
                Ok(vec![TestRun {
                    started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
                    reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
                    leftovers: vec![], rows: vec![Row::new(WT, id, "h")], group: None,
                    untracked: Vec::new(), fault: None,
                }])
            });
            let after_run = Instant::now();
            assert_eq!(result, Ok(()), "{label}: launch result");
            assert_eq!(calls.into_inner().unwrap(), expected_calls, "{label}: calls");
            assert_eq!(exit_code(&report), 1, "{label}: exit code");
            assert_eq!(report.refusal, None, "{label}: refusal");
            let ran = report.ran.iter().find(|ran| ran.case.id == "new");
            assert!(ran.is_some(), "{label}: new must be in report.ran");
            let ran = ran.unwrap();
            assert_eq!(ran.outcome, "error", "{label}: reported outcome");
            let last_return = before_return.into_inner().unwrap().unwrap();
            assert!((last_return..=after_run).contains(&ran.ended_monotonic), "{label}: ended after the last runner call for new");
            assert!(!report.pending.iter().any(|(case, _)| case.id == "new"), "{label}: new must not be pending");
            assert_eq!(report.remaining, 0, "{label}: remaining");
            let ids = vec!["new".to_string()];
            let index = store.registrations_of(&ids).unwrap().latest_key;
            let observations = store.observations_of(&ids).unwrap();
            assert!(index.contains_key("new"), "{label}: registration");
            let cjin_store::Newest::Usable(key) = &index["new"] else { panic!("{label}: newest unusable") };
            let Some(history) = observations.get(&("new".to_string(), key.clone())) else {
                panic!("{label}: observation")
            };
            assert_eq!(newest_read(label, history).outcome, "error", "{label}: stored outcome");
            assert_eq!(report.findings, ["unknown test new"], "{label}: findings");
            assert!(ran.output.is_empty(), "{label}: no kept output");
        }).join();
        if result.is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn a_gone_test_is_dropped_without_storing_a_result() {
    let store = Memory::default();
    let mut report = Report::default();
    let mut launch = Launch::default();
    let calls = std::sync::Mutex::new(Vec::new());
    let cases = ["first", "new", "last"].map(|id| {
        (TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } }, vec!["new test".into()])
    });
    launch.files = files_of(&cases);
    launch.run(&store, &store, "host", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        let id = &unit[0].id;
        calls.lock().unwrap().push(id.clone());
        if id == "new" {
            return Err(RunError::gone("new"));
        }
        Ok(vec![TestRun {
            started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(), duration_ms: Some(1), file_duration_ms: None,
            leftovers: vec![], rows: vec![Row::new(WT, id, "h")], group: None,
            untracked: Vec::new(), fault: None,
        }])
    }).unwrap();
    assert_eq!(calls.into_inner().unwrap(), ["first", "new", "last"]);
    assert_eq!(exit_code(&report), 0);
    assert_eq!(report.ran.iter().map(|r| r.case.id.as_str()).collect::<Vec<_>>(), ["first", "last"]);
    assert!(report.pending.is_empty());
    assert_eq!(report.remaining, 0);
    let ids = ["new".to_string()];
    assert!(store.registrations_of(&ids).unwrap().latest_key.is_empty());
    assert!(store.observations_of(&ids).unwrap().is_empty());
    assert_eq!(report.findings, ["dropped new: the run of its file collected no test by that id, so it is gone and nothing is stored for it"]);
}

#[test]
fn a_failure_for_good_starts_nothing_new_and_still_saves_the_runs_that_finished() {
    let store = Memory::default();
    let mut report = Report::default();
    let mut launch = Launch::default();
    let launched = std::sync::Mutex::new(Vec::new());
    let cases: Vec<_> = ["fatal", "slow", "never"].map(|id| {
        (TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } }, vec!["new test".to_string()])
    }).into();
    launch.files = files_of(&cases);
    let result = launch.run(&store, &store, "host", &cases, &mut report, 2, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        let id = unit[0].id.clone();
        launched.lock().unwrap().push(id.clone());
        if id == "fatal" {
            std::thread::sleep(std::time::Duration::from_millis(50));
            return Err(RunError::from(Ending::Fatal("4:startup failed".into())));
        }
        std::thread::sleep(std::time::Duration::from_millis(400));
        Ok(vec![TestRun {
            started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(), duration_ms: Some(400), file_duration_ms: None,
            leftovers: vec![], rows: vec![Row::new(WT, &id, "h")], group: None,
            untracked: Vec::new(), fault: None,
        }])
    });
    assert_eq!(result, Err(RunFault::Failed("4:startup failed".into())));
    let mut launched = launched.into_inner().unwrap();
    launched.sort();
    assert_eq!(launched, ["fatal", "slow"], "a test was started after the failure");
    let index = store.registrations_of(&["slow".to_string()]).unwrap().latest_key;
    assert!(index.contains_key("slow"), "the run that finished after the failure was not saved: {}", report.text());
    assert!(report.ran.iter().any(|ran| ran.case.id == "slow"), "{}", report.text());
}
