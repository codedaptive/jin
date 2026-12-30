// codechi:test zut
use super::refused;
use super::super::Reports;
use cjin_cases::{TestCase, TestKind, ToolFault, NO_TEMP_FOLDER};
use cjin_execution::Refused;
use cjin_rows::{Reason, Row, WT};
use cjin_runner::{Ending, MetFault, RunError, TestRun, Unkept};

#[test]
fn refused_selects_fatal_early_or_pending() {
    let cases = ["test_a.py::test_one", "test_a.py::test_two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let early = Reports::from([("test_a.py::test_one".into(), ("fail".into(), "failed".into(), 5, Default::default()))]);
    let clock = std::time::Instant::now();
    let pending = || RunError::from(Ending::Pending {
        message: "refused".into(), fault: None, tracer_fault: false, unkept: None,
        retry_on_change: None, reads: vec![],
    });
    let not_started = RunError::from(Ending::NotStarted { message: "not launched".into() });
    let stopped = RunError::from(Ending::Bounded { message: "told to stop".into(), stop: cjin_runner::StopKind::Ended })
        .with_fault(Some(MetFault::new("pytest", "pytest", "wait failed", "internal", std::time::Instant::now())));
    let epoch = std::time::SystemTime::UNIX_EPOCH;
    let launched = || TestRun {
        build_records: Default::default(),
        started: epoch + std::time::Duration::from_secs(1), started_monotonic: clock,
        ended_at: epoch + std::time::Duration::from_secs(2), ended_monotonic: clock + std::time::Duration::from_secs(1),
        evidence: cjin_rows::RunEvidence { created: std::collections::BTreeSet::from(["made".into()]), ..Default::default() },
        leftovers: vec![], input_gap: 0, outcome: String::new(), reason: None, fault: None, why: String::new(),
        output: String::new(), duration_ms: None, file_duration_ms: None, rows: vec![], group: None, untracked: vec![],
    };
    let kept = vec![Some(TestRun {
        build_records: Default::default(),
        started: launched().started, started_monotonic: clock, ended_at: launched().ended_at,
        ended_monotonic: launched().ended_monotonic, evidence: launched().evidence,
        reason: Some(Reason::Reported),
        leftovers: vec![], input_gap: 0, outcome: "fail".into(), why: String::new(),
        output: "failed".into(), duration_ms: Some(5), file_duration_ms: None, rows: vec![Row::new(WT, "left/out.rs", "hash")], group: None,
        untracked: Vec::new(), fault: None,
    }), None];
    for (label, reports, error, expected) in [
        ("no start", early.clone(), not_started.clone(), not_started),
        ("no early report", Reports::new(), pending(), RunError::from(Ending::Pending {
            message: "refused".into(), fault: None, tracer_fault: false, unkept: None,
            retry_on_change: None, reads: vec![Row::new(WT, "left/out.rs", "hash")],
        })),
        ("fatal wins", early.clone(), RunError::from(Ending::Fatal("fatal".into())), RunError::from(Ending::Fatal("fatal".into()))),
        ("stopped after failure", early.clone(), stopped.clone(), stopped.with_kept(kept.clone())),
        ("early failure", early, pending(), RunError::from(Ending::Partial).with_kept(kept)),
    ] {
        let actual = refused(&cases.each_ref(), &reports, Refused {
            error, inputs: vec![Row::new(WT, "left/out.rs", "hash")], launched: Some(launched()),
        });
        assert_eq!(actual, expected, "{label}");
    }
}

#[test]
fn refused_keeps_the_pending_reason_and_only_reported_failures_and_errors() {
    let cases = ["one", "two", "three"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let reports = Reports::from([
        ("one".into(), ("pass".into(), String::new(), 1, Default::default())),
        ("two".into(), ("fail".into(), "assertion".into(), 2, Default::default())),
        ("three".into(), ("error".into(), "E   fixture".into(), 3, Default::default())),
    ]);
    let mark = MetFault {
        fault: ToolFault::new(NO_TEMP_FOLDER, "retry"), cause: "mark".into(), met: std::time::Instant::now(),
    };
    let inputs = vec![Row::new(WT, "test_a.py", "hash")];
    for (label, unkept, fault) in [
        ("late", Some(Unkept::LateReports), None),
        ("changed", Some(Unkept::Changed("test_a.py".into())), None),
        ("mark", None, Some(mark)),
    ] {
        let pending = |reads| Ending::Pending {
            message: label.into(), fault: None, tracer_fault: false, unkept: unkept.clone(), retry_on_change: None, reads,
        };
        let actual = refused(&cases.each_ref(), &reports, Refused {
            error: RunError::from(pending(vec![])).with_fault(fault.clone()), inputs: inputs.clone(),
            launched: Some(TestRun {
                build_records: Default::default(),
                started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
                ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(),
                leftovers: vec![], input_gap: 0, outcome: String::new(), reason: None, fault: None, why: String::new(),
                output: String::new(), duration_ms: None, file_duration_ms: None, rows: vec![], group: None, untracked: vec![],
            }),
        });
        assert_eq!(actual.ending, pending(inputs.clone()), "{label}");
        assert_eq!(actual.faults, fault.as_slice(), "{label}");
        assert!(actual.started, "{label}");
        let [None, Some(failed), Some(error)] = actual.kept.as_slice() else { panic!("{label}: {actual:?}") };
        assert_eq!((failed.outcome.as_str(), failed.output.as_str()), ("fail", "assertion"), "{label}");
        assert_eq!((error.outcome.as_str(), error.why.as_str()), ("error", "fixture"), "{label}");
        assert_eq!(failed.rows, inputs, "{label}");
        assert_eq!(error.rows, inputs, "{label}");
    }
}
