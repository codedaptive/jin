// codechi:test rit
//! Drive the launches with one controlled response per test and verify both proof tables.
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::{finish::exit_code, Report};
use cjin_rows::{Row, WT};
use cjin_runner::{RunError, TestRun};
use cjin_store::{Observations, RegistrationIndex};
use store_memory::Memory;

fn pending(message: &str, tracer_fault: bool, tree_changed: bool) -> RunError {
    RunError::Pending {
        message: message.into(),
        fault: (!tree_changed).then(|| message.into()),
        tracer_fault,
        tree_changed, retry_on_change: None,
    }
}

/// Test a problem between successful runs. A stopped run of launches must never call the last runner.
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
    let result = launch.run(
        &store,
        "host",
        &cases,
        &mut report,
        1, |_| true,
        |unit| {
            let case = unit[0];
            launched.lock().unwrap().push(case.id.clone());
            if let Some((_, error)) = errors.iter().find(|(id, _)| *id == case.id) {
                return Err(error.clone());
            }
            Ok(vec![TestRun {
                input_gap: 0,
                outcome: "pass".into(),
                why: String::new(),
                output: String::new(),
                duration_ms: 20,
                leftovers: vec![],
                rows: vec![Row::new(WT, &case.id, "h")],
                group: None,
            }])
        },
    );
    assert_eq!(launched.into_inner().unwrap(), calls);
    for (test, error) in errors {
        if let RunError::Pending { fault, .. } = error {
            assert_eq!(launch.faults.get(*test), fault.as_ref());
        }
    }
    match result {
        Ok(()) => assert_eq!(exit_code(&report, launch.tracer_fault), exit),
        Err(e) => assert_eq!(e, "4:startup failed"),
    }
    let ids: Vec<String> = cases.iter().map(|(case, _)| case.id.clone()).collect();
    let index = store.registrations_of(&ids).unwrap().latest_key;
    let observations = store.observations_of(&ids).unwrap();
    assert_eq!((index.len(), observations.len()), (expected.len(), expected.len()));
    for id in expected {
        let key = &index[*id];
        assert_eq!(observations[&(id.to_string(), key.clone())][0].outcome, "pass");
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
fn a_lost_record_or_unannounced_child_leaves_only_its_test_pending() {
    for cause in ["ReadLost", "NotInjected"] {
        let failure = pending(cause, true, false);
        let report = fixture(&[("lost", failure)], &["first", "last"], &["first", "lost", "last"], 4);
        assert_eq!(report.pending[0].0.id, "lost");
        assert_eq!(report.refusal.as_deref(), Some(cause));
    }
}
#[test]
fn an_unseen_reader_refuses_only_its_test() {
    let failure = pending("reader (Protected)", false, false);
    let report = fixture(&[("unseen", failure)], &["first", "last"], &["first", "unseen", "last"], 3);
    assert_eq!(report.pending[0].0.id, "unseen");
}
#[test]
fn a_changed_input_keeps_the_prefix_and_runs_the_next_test() {
    let failure = pending("target-t2/debug changed", false, true);
    let report = fixture(&[("edit", failure)], &["first", "last"], &["first", "edit", "last"], 3);
    assert_eq!(report.pending[0].0.id, "edit");
    assert_eq!(report.refusal.as_deref(), Some("target-t2/debug changed"));
}
#[test]
fn a_tracer_fault_wins_in_either_order_and_both_diagnoses_survive() {
    let mut problems = [
        ("a", pending("a lost", true, false)),
        ("b", pending("b unseen", false, false)),
    ];
    for _ in 0..2 {
        let report = fixture(
            &problems,
            &["first", "last"],
            &["first", problems[0].0, problems[1].0, "last"],
            4,
        );
        let message = report.refusal.unwrap();
        assert!(message.contains("a lost") && message.contains("b unseen"));
        problems.reverse();
    }
}
#[test]
fn a_global_fault_stops_immediately() {
    let error = RunError::Fatal("4:startup failed".into());
    fixture(&[("start", error)], &["first"], &["first", "start"], 4);
}
#[test]
fn unknown_test_does_not_stop_launches_or_count_as_a_trace_fault() {
    let failure = RunError::unknown("missing");
    let report = fixture(&[("missing", failure)], &["first", "last"], &["first", "missing", "last"], 3);
    assert_eq!(report.refusal.as_deref(), Some("unknown test missing"));
}

#[test]
fn learned_program_requests_a_retry_without_a_refusal_or_observation() {
    let failure = RunError::Learned(vec!["tool".into()]);
    let report = fixture(&[("new", failure)], &["first", "last"], &["first", "new", "last"], 5);
    assert_eq!(report.pending[0].1, ["program tool is now built under the tracer; prove again"]);
    assert!(report.refusal.is_none());
}
