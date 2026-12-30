// codechi:test zut
use crate::{Answer, Ran, Report};
use cjin_cases::{TestCase, TestKind};
use cjin_rows::Reason;

macro_rules! fault_order_cases {
    ($($name:ident: ($exit:expr, $stop:expr, $json_stop:tt, $json_work:tt, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report { exit: $exit, stop_line: $stop.map(String::from), ..Report::default() };
            report.add_fault(cjin_cases::ToolFault::new("git", "run git"));
            report.add_fault(cjin_cases::ToolFault::new("usage", "cjin prove --level zut"));
            assert_eq!(report.text().lines().collect::<Vec<_>>(), $expected);
            let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
            assert_eq!(json.get("stop_line"), Some(&serde_json::json!($json_stop)));
            assert_eq!(json.get("work_stopped"), Some(&serde_json::json!($json_work)));
        })+
    };
}

#[test]
fn text_names_set_aside_once_in_order() {
    let report = Report {
        set_aside: Some(("/r/.cjin/store.db".into(), "/r/.cjin/store-2.db".into())),
        not_run: vec!["one".into()],
        refusal: Some("no".into()),
        findings: vec!["found".into()],
        ..Report::default()
    };
    let text = report.text();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines, [
        "not run: one",
        "store set aside: /r/.cjin/store.db is no longer read; results are kept in /r/.cjin/store-2.db",
        "refused: no",
        "finding: found",
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 0",
    ]);
    assert!(!Report::default().text().lines().any(|line| line.starts_with("store set aside:")));
}

const UNLISTABLE: &str = "zone:a: its tests cannot be known: the last listing of py:a failed for the files it holds now (x). Fix what stopped it, then prove.";

fault_order_cases! {
    exit_one_with_stop: (1, Some("build failed: x"), "build failed: x", null, [
        "tool fault: git; slower path: run git",
        "tool fault: usage; slower path: cjin prove --level zut",
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 1",
        "build failed: x",
    ]),
    exit_one_with_unlistable_root: (1, Some(UNLISTABLE), UNLISTABLE, null, [
        "tool fault: git; slower path: run git",
        "tool fault: usage; slower path: cjin prove --level zut",
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 1",
        UNLISTABLE,
    ]),
    exit_five_with_stop: (5, Some("Jin was told to stop; it ended 0 runs and launched nothing more."), null, "Jin was told to stop; it ended 0 runs and launched nothing more.", [
        "tool fault: git; slower path: run git",
        "tool fault: usage; slower path: cjin prove --level zut",
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 5",
        "Jin was told to stop; it ended 0 runs and launched nothing more.",
    ]),
    exit_five_without_stop: (5, None::<&str>, null, null, [
        "tool fault: git; slower path: run git",
        "tool fault: usage; slower path: cjin prove --level zut",
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 5",
    ]),
    exit_four_with_stop: (4, Some("stop"), null, null, [
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 4",
        "stop",
        "tool fault: usage; slower path: cjin prove --level zut",
        "tool fault: git; slower path: run git",
    ]),
    exit_zero_with_stop: (0, Some("stop"), null, null, [
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 0",
        "tool fault: usage; slower path: cjin prove --level zut",
        "tool fault: git; slower path: run git",
    ]),
}

#[test]
fn ran_block_gives_the_reason_word_and_the_why() {
    let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    for (outcome, reason, why_error, output, expected) in [
        ("error", Some(Reason::Signal("SIGKILL".into())), "", "", vec!["ran error 0.00s py:t (signal SIGKILL)"]),
        ("error", Some(Reason::Exit(3)), "", "", vec!["ran error 0.00s py:t (exit 3)"]),
        ("error", None, "", "", vec!["ran error 0.00s py:t"]),
        ("error", Some(Reason::Reported), "  An ignored test failed.  ", "failure output", vec![
            "ran error 0.00s py:t (reported)", "    An ignored test failed.", "    failure output",
        ]),
        ("error", Some(Reason::Unclear), "Run the tests again.", "", vec![
            "ran error 0.00s py:t (unclear)", "    Run the tests again.",
        ]),
        ("error", None, "  ", "", vec!["ran error 0.00s py:t"]),
        ("skipped", Some(Reason::Reported), "Hidden why", "hidden output", vec!["skipped 1: py:t"]),
    ] {
        let report = Report {
            ran: vec![Ran {
                case: case.clone(), outcome: outcome.into(), result_id: String::new(),
                why_error: why_error.into(), reason: reason.clone(), seconds: Some(0.0), output: output.into(),
                rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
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
fn answered_line_gives_the_reason_before_the_result_id() {
    for (reason, expected) in [
        (Some(Reason::Exit(3)), "answered fail py:t (exit 3) (result r)"),
        (None, "answered fail py:t (result r)"),
    ] {
        let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
        let report = Report {
            answered: vec![(case, Answer {
                outcome: "fail".into(), result_id: "r".into(), message: String::new(), reason: reason.clone(),
            })],
            ..Report::default()
        };
        let text = report.text();
        let lines: Vec<_> = text.lines().filter(|line| line.starts_with("answered ")).collect();
        assert_eq!(lines, [expected], "{reason:?}: {text}");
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

#[test]
fn text_cuts_pending_reasons() {
    let case = || TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    let reasons: Vec<String> = (1..=12).map(|n| format!("r{n}")).collect();
    let mut failures = Vec::new();
    for (count, expected) in [
        (10, "not run py:t (r1, r2, r3, r4, r5, r6, r7, r8, r9, r10)"),
        (12, "not run py:t (r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, and 2 more)"),
    ] {
        let report = Report { pending: vec![(case(), reasons[..count].to_vec())], ..Report::default() };
        let text = report.text();
        let actual = text.lines().next().unwrap();
        if actual != expected {
            failures.push(format!("pending {count}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn text_why_lines_under_the_ran_line_before_the_output() {
    let case = || TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    let mut report = Report {
        ran: vec![Ran {
            case: case(), outcome: "error".into(), why_error: (1..=60).map(|n| format!("e{n}")).collect::<Vec<_>>().join("\n"),
            reason: None, seconds: Some(0.0), result_id: String::new(), output: String::new(), rows: vec![], reads: vec![],
            compiled: Default::default(), why: vec![], duration_ms: Some(0), file_duration_ms: None,
        }],
        ..Report::default()
    };
    let text = report.text();
    assert!(text.starts_with(concat!(
        "ran error 0.00s py:t\n    10 earlier lines (31 bytes) not shown\n",
        "    e11\n    e12\n    e13\n    e14\n    e15\n    e16\n    e17\n    e18\n    e19\n    e20\n",
        "    e21\n    e22\n    e23\n    e24\n    e25\n    e26\n    e27\n    e28\n    e29\n    e30\n",
        "    e31\n    e32\n    e33\n    e34\n    e35\n    e36\n    e37\n    e38\n    e39\n    e40\n",
        "    e41\n    e42\n    e43\n    e44\n    e45\n    e46\n    e47\n    e48\n    e49\n    e50\n",
        "    e51\n    e52\n    e53\n    e54\n    e55\n    e56\n    e57\n    e58\n    e59\n    e60\n"
    )), "{text}");
    report.ran[0].why_error = " \t\n ".into();
    assert_eq!(report.text().lines().next(), Some("ran error 0.00s py:t"));

    let mut failures = Vec::new();
    for (name, outcome, why, output, expected) in [
        ("pass reasons bounded", "pass", vec!["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11", "r12"], "hidden output", vec![
            "ran pass  0.00s py:t", "    r1", "    r2", "    r3", "    r4", "    r5", "    r6",
            "    r7", "    r8", "    r9", "    r10", "    and 2 more",
        ]),
        ("fail reasons before output", "fail", vec!["picked: a changed"], "out", vec![
            "ran fail  0.00s py:t", "    picked: a changed", "    out",
        ]),
    ] {
        report.ran[0].outcome = outcome.into();
        report.ran[0].why_error.clear();
        report.ran[0].why = why.into_iter().map(String::from).collect();
        report.ran[0].output = output.into();
        let text = report.text();
        let actual: Vec<_> = text.lines().take_while(|line| line.starts_with("ran ") || line.starts_with("    ")).collect();
        if actual != expected {
            failures.push(format!("{name}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
