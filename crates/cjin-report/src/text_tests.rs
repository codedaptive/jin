// codechi:test zut
use crate::{Ran, Report};
use cjin_cases::{TestCase, TestKind};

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
    exit_five_with_stop: (5, Some("Jin was told to stop; 0 runs ended."), null, "Jin was told to stop; 0 runs ended.", [
        "tool fault: git; slower path: run git",
        "tool fault: usage; slower path: cjin prove --level zut",
        "0 tests: 0 answered, 0 ran, 0 remaining. exit 5",
        "Jin was told to stop; 0 runs ended.",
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
fn text_bounds_inline_why_error() {
    let case = || TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
    let mut report = Report {
        ran: vec![Ran {
            case: case(), outcome: "error".into(), why_error: (1..=60).map(|n| format!("e{n}")).collect::<Vec<_>>().join("\n"),
            seconds: 0.0, result_id: String::new(), output: String::new(), rows: vec![], reads: vec![],
            compiled: Default::default(), why: vec![], duration_ms: 0,
        }],
        ..Report::default()
    };
    let text = report.text();
    assert!(text.starts_with(concat!(
        "ran error 0.00s py:t (10 earlier lines (31 bytes) not shown\n",
        "e11\ne12\ne13\ne14\ne15\ne16\ne17\ne18\ne19\ne20\n",
        "e21\ne22\ne23\ne24\ne25\ne26\ne27\ne28\ne29\ne30\n",
        "e31\ne32\ne33\ne34\ne35\ne36\ne37\ne38\ne39\ne40\n",
        "e41\ne42\ne43\ne44\ne45\ne46\ne47\ne48\ne49\ne50\n",
        "e51\ne52\ne53\ne54\ne55\ne56\ne57\ne58\ne59\ne60)\n"
    )), "{text}");
    report.ran[0].why_error = " \t\n ".into();
    assert_eq!(report.text().lines().next(), Some("ran error 0.00s py:t"));
}
