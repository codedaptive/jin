// codechi:test zut
use crate::{Ran, Report, TestCase};
use cjin_cases::TestKind;
use cjin_rows::Reason;

#[test]
fn ran_line_gives_the_reason_word() {
    let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    for (reason, expected) in [
        (Some(Reason::Signal("SIGKILL".into())), "ran error 0.00s py:t (signal SIGKILL)"),
        (Some(Reason::Exit(3)), "ran error 0.00s py:t (exit 3)"),
        (Some(Reason::Unclear), "ran error 0.00s py:t (unclear)"),
        (None, "ran error 0.00s py:t"),
    ] {
        let report = Report {
            ran: vec![Ran {
                case: case.clone(), outcome: "error".into(), result_id: String::new(),
                why_error: "the cause in prose".into(), reason: reason.clone(), seconds: 0.0, output: String::new(),
                rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
            }],
            ..Report::default()
        };
        let text = report.text();
        assert_eq!(text.lines().find(|line| line.starts_with("ran ")), Some(expected), "{reason:?}: {text}");
    }
}

#[test]
fn left_out_line_names_the_last_result_for_that_test_only() {
    let report = Report {
        left_out: vec![("one".into(), "a/data".into()), ("two".into(), "b/data".into())],
        last_results: [("one".into(), "fail".into())].into(),
        ..Report::default()
    };
    let text = report.text();
    let lines: Vec<_> = text.lines().filter(|line| line.starts_with("left out ")).collect();
    assert_eq!(lines, [
        "left out one: this folder does not hold a/data; last result: fail",
        "left out two: this folder does not hold b/data",
    ]);
}
