use super::problem_report::problem_report;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

#[test]
fn exit_ranking_errors_respect_findings_stops_and_failed_runs() {
    let stopped = cjin_runner::told_to_stop("pytest");
    let bound = cjin_runner::stopped_text("pytest", std::time::Duration::ZERO, true, "build");
    for (error, allow, failed, earlier, expected, token) in [
        ("fault", true, false, None, Err(()), "fault"),
        ("1:finding", true, false, None, Ok(1), "finding"),
        ("1:finding", false, false, None, Err(()), "finding"),
        ("3:x", true, false, None, Err(()), "x"),
        (stopped.as_str(), false, false, None, Ok(5), stopped.as_str()),
        (bound.as_str(), false, false, None, Ok(5), bound.as_str()),
        (stopped.as_str(), false, false, Some("refused"), Err(()), "refused"),
        ("4:fault", true, true, None, Ok(1), "fault"),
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
        let row = format!("{error} allow={allow} failed={failed} earlier={earlier:?}");
        let result = problem_report(report, error, false, allow);
        assert_eq!(result.as_ref().map(|r| r.exit).map_err(|_| ()), expected, "{row}");
        match result {
            Err(message) => assert!(message.lines().any(|line| line == token), "{row}"),
            Ok(report) if failed => assert_eq!(
                report.refusal.as_deref().and_then(|s| s.lines().next()), Some(token), "{row}"
            ),
            Ok(report) => {
                assert_eq!(report.findings.first().map(String::as_str), Some(token), "{row}");
                if error == bound {
                    assert_eq!(report.findings.last().map(String::as_str), Some("Repeat the same command."), "{row}");
                }
            },
        }
    }
}
