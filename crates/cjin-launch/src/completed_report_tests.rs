use super::*;
use cjin_cases::TestKind;

#[test]
fn report_preserves_measured_and_unmeasured_duration() {
    let case = TestCase {
        id: "p:pair.py::A".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "pair.py::A".into() },
    };
    for (duration, file_duration, seconds) in [
        (None, Some(12000), None),
        (Some(0), None, Some(0.0)),
        (Some(1500), None, Some(1.5)),
    ] {
        let mut report = Report::default();
        let done = Completed { case: &case, why: &[], tests_left: vec![], run: TestRun {
            started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
            ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
            leftovers: vec![], duration_ms: duration, file_duration_ms: file_duration,
            rows: vec![], group: None, untracked: Vec::new(), fault: None,
        } };
        done.report(&Launch::default(), &mut report, "result".into(), None);
        assert_eq!(report.ran.len(), 1);
        assert_eq!(report.ran[0].duration_ms, duration);
        assert_eq!(report.ran[0].file_duration_ms, file_duration);
        assert_eq!(report.ran[0].seconds, seconds);
    }
}

#[test]
fn report_carries_the_runs_settlement_evidence() {
    let case = TestCase {
        id: "p:pair.py::A".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "pair.py::A".into() },
    };
    let started = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1);
    let ended_at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(2);
    let started_monotonic = std::time::Instant::now();
    let ended_monotonic = started_monotonic + std::time::Duration::from_secs(5);
    let evidence = cjin_rows::RunEvidence { created: ["a/new.rs".into()].into(), ..Default::default() };
    let mut report = Report::default();
    let done = Completed { case: &case, why: &[], tests_left: vec!["p:pair.py::B".into()], run: TestRun {
        started, started_monotonic, ended_at, ended_monotonic, evidence: evidence.clone(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: None, file_duration_ms: None,
        rows: vec![], group: None, untracked: Vec::new(), fault: None,
    } };
    done.report(&Launch::default(), &mut report, String::new(), Some("run".into()));
    let ran = &report.ran[0];
    assert_eq!((ran.started, ran.started_monotonic, ran.ended_at, ran.ended_monotonic),
        (started, started_monotonic, ended_at, ended_monotonic));
    assert_eq!(ran.evidence, evidence);
    assert_eq!(ran.tests_left, ["p:pair.py::B"]);
    assert_eq!(ran.staged_run.as_deref(), Some("run"));
}
