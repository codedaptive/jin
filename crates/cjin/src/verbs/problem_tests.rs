use super::problem;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

#[test]
fn errors_respect_findings_stops_and_failed_runs() {
    let stopped = cjin_runner::told_to_stop("pytest");
    for (error, allow, failed, earlier, expected) in [
        ("fault", true, false, None, 4),
        ("1:finding", true, false, None, 1),
        ("1:finding", false, false, None, 4),
        ("3:x", true, false, None, 4),
        (stopped.as_str(), false, false, None, 5),
        (stopped.as_str(), false, false, Some("refused"), 4),
        (stopped.as_str(), false, true, Some("refused"), 1),
        ("4:fault", true, true, None, 1),
    ] {
        let mut report = Report { refusal: earlier.map(str::to_owned), ..Report::default() };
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
