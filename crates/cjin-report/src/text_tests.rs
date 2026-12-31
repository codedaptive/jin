// codechi:test zut
use crate::{Ran, Report, TestCase};
use cjin_cases::TestKind;
use cjin_rows::Reason;

const IGNORED: &str = "an ignored test failed; Jin cannot tell a failing live service from failing code";
const SWIFT: &str = "the run stopped before Swift Testing wrote its results, and its console says a test printed as \
    total() failed; Jin cannot tell which of swift:A/total(), swift:B/total() it was, so none of them passes: run them again";

#[test]
fn every_left_out_test_names_its_path_even_past_ten() {
    let report = Report {
        left_out: (1..=12).map(|n| (format!("py:test{n}"), format!("data/{n}.py"))).collect(),
        ..Report::default()
    };
    let text = report.text();
    for n in 1..=12 {
        assert!(text.contains(&format!("left out py:test{n}: this folder does not hold data/{n}.py")));
    }
}

#[test]
fn ran_block_gives_the_reason_word_and_the_why() {
    let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    let ignored = format!("    {IGNORED}");
    let swift = format!("    {SWIFT}");
    let long = (1..=60).map(|n| format!("e{n}")).collect::<Vec<_>>().join("\n");
    let bounded = vec![
        "ran error 0.00s py:t (reported)", "    10 earlier lines (31 bytes) not shown",
        "    e11", "    e12", "    e13", "    e14", "    e15", "    e16", "    e17", "    e18", "    e19", "    e20",
        "    e21", "    e22", "    e23", "    e24", "    e25", "    e26", "    e27", "    e28", "    e29", "    e30",
        "    e31", "    e32", "    e33", "    e34", "    e35", "    e36", "    e37", "    e38", "    e39", "    e40",
        "    e41", "    e42", "    e43", "    e44", "    e45", "    e46", "    e47", "    e48", "    e49", "    e50",
        "    e51", "    e52", "    e53", "    e54", "    e55", "    e56", "    e57", "    e58", "    e59", "    e60",
    ];
    for (outcome, reason, why_error, expected) in [
        ("error", Some(Reason::Signal("SIGKILL".into())), "", vec!["ran error 0.00s py:t (signal SIGKILL)"]),
        ("error", Some(Reason::Exit(3)), "", vec!["ran error 0.00s py:t (exit 3)"]),
        ("error", None, "", vec!["ran error 0.00s py:t"]),
        ("error", Some(Reason::Reported), IGNORED, vec!["ran error 0.00s py:t (reported)", ignored.as_str()]),
        ("error", Some(Reason::Unclear), SWIFT, vec!["ran error 0.00s py:t (unclear)", swift.as_str()]),
        ("error", Some(Reason::Reported), long.as_str(), bounded),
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
fn text_cuts_pending_reasons() {
    let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    let report = Report {
        pending: vec![(case, (1..=12).map(|n| format!("r{n}")).collect())],
        ..Report::default()
    };
    let lines: Vec<_> = report.text().lines().filter(|line| line.starts_with("not run ")).map(str::to_owned).collect();
    assert_eq!(lines, ["not run py:t (r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, and 2 more)"]);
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
