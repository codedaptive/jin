// codechi:test zut
use super::problem_report::problem_report;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

#[test]
fn errors_respect_findings_stops_and_failed_runs() {
    let stopped = cjin_runner::told_to_stop("pytest");
    let unsaved = format!("4:{stopped}\nstore not ready, results not kept: r\ntool fault: store-not-ready; slower path: p");
    for (error, allow, failed, earlier, expected, token) in [
        ("fault", true, false, None, Err(()), "fault"),
        ("1:finding", true, false, None, Ok(1), "finding"),
        ("1:finding", false, false, None, Err(()), "finding"),
        ("3:x", true, false, None, Err(()), "x"),
        (stopped.as_str(), false, false, None, Ok(5), stopped.as_str()),
        (stopped.as_str(), false, false, Some("refused"), Err(()), "refused"),
        (unsaved.as_str(), false, false, None, Err(()), "tool fault: store-not-ready; slower path: p"),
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
            Ok(report) => assert_eq!(report.findings.first().map(String::as_str), Some(token), "{row}"),
        }
    }
}

#[test]
fn a_read_only_refusal_from_core_exits_4_internal() {
    let refusal = cjin_store::ReadOnlyRefusal::new("save_inventory").to_string();
    let internal = "tool fault: internal; slower path: the tests run by their own tool, without Jin";
    for error in [refusal.clone(), format!("4:{refusal}")] {
        let Err(text) = problem_report(Report::default(), &error, false, true) else { panic!("{error}: text gave a report") };
        assert_eq!(text.lines().last(), Some(internal), "{error}");
        assert!(text.lines().any(|line| line == refusal), "{error}");
        let report = problem_report(Report::default(), &error, true, true).unwrap();
        let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
        assert_eq!(json["exit"], 4, "{error}");
        assert_eq!(json["fault"]["reason"], "internal", "{error}");
    }
}
