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
        let done = Completed { case: &case, why: &[], run: TestRun {
            started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
            ended_at: std::time::UNIX_EPOCH, evidence: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
            leftovers: vec![], duration_ms: duration, file_duration_ms: file_duration,
            rows: vec![], group: None, untracked: Vec::new(), fault: None,
        } };
        done.report(&Launch::default(), &mut report, "result".into());
        assert_eq!(report.ran.len(), 1);
        assert_eq!(report.ran[0].duration_ms, duration);
        assert_eq!(report.ran[0].file_duration_ms, file_duration);
        assert_eq!(report.ran[0].seconds, seconds);
    }
}
