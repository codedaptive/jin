use super::problem;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

#[test]
fn errors_respect_findings_stops_and_failed_runs() {
    let stopped = cjin_runner::told_to_stop("pytest");
    for (error, allow, failed, expected) in [
        ("fault", true, false, 4),
        ("1:finding", true, false, 1),
        ("1:finding", false, false, 4),
        ("3:x", true, false, 4),
        (stopped.as_str(), false, false, 5),
        ("4:fault", true, true, 1),
    ] {
        let mut report = Report::default();
        if failed {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), why_error: String::new(), seconds: 0.0, result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: 0,
            });
        }
        assert_eq!(problem(report, error, false, allow), expected, "{error} allow={allow} failed={failed}");
    }
}
