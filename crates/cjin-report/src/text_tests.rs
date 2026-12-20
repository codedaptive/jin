// codechi:test zut
use crate::{Ran, Report, TestCase};
use cjin_cases::TestKind;
use cjin_rows::Reason;

const IGNORED: &str = "an ignored test failed; Jin cannot tell a failing live service from failing code";
const SWIFT: &str = "the run stopped before Swift Testing wrote its results, and its console says a test printed as \
    total() failed; Jin cannot tell which of swift:A/total(), swift:B/total() it was, so none of them passes: run them again";

#[test]
fn ran_block_gives_the_reason_word_and_the_why() {
    let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    let ignored = format!("    {IGNORED}");
    let swift = format!("    {SWIFT}");
    for (outcome, reason, why_error, expected) in [
        ("error", Some(Reason::Signal("SIGKILL".into())), "", vec!["ran error 0.00s py:t (signal SIGKILL)"]),
        ("error", Some(Reason::Exit(3)), "", vec!["ran error 0.00s py:t (exit 3)"]),
        ("error", None, "", vec!["ran error 0.00s py:t"]),
        ("error", Some(Reason::Reported), IGNORED, vec!["ran error 0.00s py:t (reported)", ignored.as_str()]),
        ("error", Some(Reason::Unclear), SWIFT, vec!["ran error 0.00s py:t (unclear)", swift.as_str()]),
        ("skipped", Some(Reason::Reported), "", vec!["skipped 1: py:t"]),
    ] {
        let report = Report {
            ran: vec![Ran {
                case: case.clone(), outcome: outcome.into(), result_id: String::new(),
                why_error: why_error.into(), reason: reason.clone(), seconds: 0.0, output: String::new(),
                rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
            }],
            ..Report::default()
        };
        let text = report.text();
        let block: Vec<&str> = text.lines()
            .skip_while(|line| !line.starts_with("ran ") && !line.starts_with("skipped "))
            .take_while(|line| line.starts_with("ran ") || line.starts_with("skipped ") || line.starts_with("    "))
            .collect();
        assert_eq!(block, expected, "{outcome} {reason:?}: {text}");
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
