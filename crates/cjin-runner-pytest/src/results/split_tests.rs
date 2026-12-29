use super::*;
use cjin_rows::Reason::{self, Exit, Reported, Unclear};

#[test]
fn split_keeps_reported_results_after_a_failed_wait() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let fault = cjin_runner::MetFault::new("pytest", "pytest", "wait failed", "internal", std::time::Instant::now());
    let mut failed = Vec::new();
    for (label, count, nodes, outcomes) in [
        ("partial report", 2, vec!["one"], vec![Some("pass"), None]),
        ("single reported", 1, vec!["one"], vec![Some("pass")]),
        ("single unreported", 1, vec![], vec![None]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let run = TestRun {
                leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: Some(Unclear), why: "wait failed".into(),
                output: String::new(), duration_ms: 10, rows: vec![], group: None,
                untracked: vec![], fault: Some(fault.clone()),
            };
            let reports = nodes.iter().map(|node| ((*node).into(), ("pass".into(), String::new(), 1, BTreeSet::new()))).collect();
            let result = split(&cases.each_ref()[..count], reports, Some(0), run, None, false);
            let Err(RunError { ending: Ending::Unfinished { .. }, kept, faults, .. }) = result else { panic!("{label}: {result:?}") };
            assert_eq!(faults.as_slice(), std::slice::from_ref(&fault));
            assert_eq!(kept.iter().map(|r| r.as_ref().map(|r| r.outcome.as_str())).collect::<Vec<_>>(), outcomes);
            assert!(kept.iter().flatten().all(|r| r.fault.is_none()));
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

macro_rules! faulted_stray_rows {
    ($($name:ident: $second:literal, $kept:expr;)+) => {$ (
        #[test]
        fn $name() { faulted_stray_row($second, $kept); }
    )+};
}

faulted_stray_rows! {
    faulted_stray_keeps_only_asked_failure: "fail", [None, Some("fail")];
    faulted_stray_keeps_no_passes: "pass", [None, None];
}

fn faulted_stray_row(second: &str, expected: [Option<&str>; 2]) {
    let cases = ["a", "b"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let fault = cjin_runner::MetFault::new("pytest", "pytest", "wait failed", "internal", std::time::Instant::now());
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: Some(Unclear), why: "wait failed".into(),
        output: String::new(), duration_ms: 10, rows: vec![], group: None,
        untracked: vec![], fault: Some(fault.clone()),
    };
    let reports = [("a", "pass"), ("b", second), ("c", "pass")].into_iter()
        .map(|(node, outcome)| (node.into(), (outcome.into(), format!("{node} output"), 1, BTreeSet::new())))
        .collect();
    let result = split(&cases.each_ref(), reports, Some(1), run, None, false);
    let Err(RunError { ending: Ending::Unfinished { .. }, kept, faults, .. }) = result else { panic!("{result:?}") };
    assert_eq!(faults.as_slice(), std::slice::from_ref(&fault));
    assert_eq!(kept.iter().map(|r| r.as_ref().map(|r| r.outcome.as_str())).collect::<Vec<_>>(), expected);
    if let Some(failure) = &kept[1] {
        assert_eq!(failure, &TestRun {
            leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: Some(Reported), why: String::new(),
            output: "b output".into(), duration_ms: 1, rows: vec![], group: None, untracked: vec![], fault: None,
        });
    }
}

#[test]
fn split_reasons() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    for (count, reports, code, reason, outcome, stop, expected) in [
        (2, vec!["skipped", "pass"], Some(0), Exit(0), "pass", None, vec![Some(Reported), Some(Reported)]),
        (1, vec!["skipped"], Some(0), Reported, "pass", None, vec![Some(Reported)]),
        (2, vec!["fail", "pass"], Some(1), Reported, "fail", None, vec![Some(Reported), Some(Reported)]),
        (1, vec![], Some(1), Reported, "fail", None, vec![Some(Exit(1))]),
        (1, vec![], Some(0), Reported, "pass", None, vec![Some(Unclear)]),
        (1, vec![], Some(3), Exit(3), "error", None, vec![Some(Exit(3))]),
        (1, vec![], Some(3), Unclear, "error", None, vec![Some(Exit(3))]),
        #[cfg(unix)]
        (1, vec![], None, run_reason(false, None, Some(9), false), "error", None, vec![Some(Reason::Signal("SIGKILL".into()))]),
        (1, vec![], None, Reason::Limit, "error", None, vec![Some(Reason::Limit)]),
        (1, vec!["fail"], None, Reason::Limit, "error", None, vec![Some(Reported)]),
        (1, vec!["pass"], Some(1), Reported, "fail", None, vec![Some(Unclear)]),
        (2, vec!["pass"], Some(1), Exit(1), "error", Some(None), vec![Some(Reported), None]),
        (2, vec!["pass"], Some(1), Exit(1), "error", Some(Some(StopKind::Bound)), vec![Some(Reported), None]),
        (2, vec!["pass"], Some(1), Exit(1), "error", Some(Some(StopKind::Ended)), vec![Some(Reported), None]),
        (2, vec!["pass"], None, Unclear, "error", Some(Some(StopKind::Ended)), vec![Some(Reported), None]),
        (2, vec!["pass", "pass"], Some(2), Exit(2), "error", Some(None), vec![Some(Reported), Some(Reported)]),
        (1, vec!["fail"], Some(1), Reported, "fail", None, vec![Some(Reported)]),
        (1, vec!["pass"], Some(3), Exit(3), "error", None, vec![Some(Unclear)]),
    ] {
        let limit = reason == Reason::Limit;
        let run = TestRun {
            leftovers: vec![], input_gap: 0, outcome: outcome.into(), reason: Some(reason), why: "slow".into(),
            output: "ModuleNotFoundError: No module named 'pytest'\n".into(), duration_ms: 10, rows: vec![], group: None,
            untracked: Vec::new(), fault: None,
        };
        let entries = ["one", "two"].into_iter().zip(&reports).map(|(node, said)| {
            (node.into(), ((*said).into(), String::new(), 1, BTreeSet::new()))
        }).collect();
        let result = split(&cases.each_ref()[..count], entries, code, run, stop.flatten(), stop.is_some());
        let cut = match &result {
            Err(RunError { ending: Ending::Bounded { stop, .. }, .. }) => Some(*stop),
            _ => None,
        };
        assert_eq!(cut, stop.flatten(), "{stop:?}");
        assert_eq!(matches!(&result, Err(RunError { ending: Ending::Unknown { .. }, .. })), reports.is_empty() && !limit, "{code:?} {outcome}");
        if limit && reports.is_empty() {
            assert!(matches!(&result, Ok(runs) if runs[0].outcome == "error" && runs[0].why == "slow"), "{result:?}");
        }
        if limit && reports == ["fail"] {
            assert!(matches!(&result, Ok(runs) if runs[0].outcome == "fail" && runs[0].why.is_empty()), "{result:?}");
        }
        let actual: Vec<_> = match result {
            Ok(runs) => {
                if reports == ["skipped", "pass"] {
                    assert_eq!(runs.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), ["skipped", "pass"]);
                }
                if reports == ["skipped"] {
                    assert!(runs[0].outcome == "skipped" && runs[0].why.is_empty(), "{runs:?}");
                }
                runs.into_iter().map(|test| test.reason).collect()
            }
            Err(RunError { ending: Ending::Partial | Ending::Bounded { .. }, kept, .. }) => {
                kept.into_iter().map(|test| test.and_then(|t| t.reason)).collect()
            }
            Err(RunError { ending: Ending::Unknown { message, reason }, .. }) => {
                assert_eq!(message, "unknown test pytest:one\nModuleNotFoundError: No module named 'pytest'\n");
                vec![Some(reason)]
            },
            Err(error) => panic!("{error:?}"),
        };
        assert_eq!(actual, expected, "{reports:?} {outcome} {stop:?}");
    }
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: Some(Exit(1)), why: String::new(),
        output: String::new(), duration_ms: 10, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    };
    let entries = [("one", "skipped"), ("two", "pass")].into_iter()
        .map(|(node, said)| (node.into(), (said.into(), String::new(), 1, BTreeSet::new()))).collect();
    let error = split(&cases.each_ref(), entries, Some(1), run, None, false).unwrap_err();
    assert!(format!("{error:?}").contains("unknown test"), "{error:?}");
}

#[test]
fn split_words_a_cut_run_by_its_kind() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    for (stop, message) in [
        (StopKind::Refused, cjin_runner::refused_by_stop("pytest:one")),
        (StopKind::Ended, cjin_runner::told_to_stop("pytest:one")),
        (StopKind::Bound, cjin_runner::stopped_at_bound("pytest:one", std::time::Duration::from_secs(7))),
    ] {
        let run = TestRun {
            reason: Some(Unclear), outcome: "error".into(), output: String::new(), why: String::new(),
            duration_ms: 7_000, input_gap: 0, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None,
        };
        let cut = split(&cases.each_ref(), Reports::new(), None, run, Some(stop), false);
        assert_eq!(cut, Err(RunError::from(Ending::Bounded { stop, message }).with_kept(vec![None, None])));
    }
}

#[test]
fn split_error_rows_give_the_error_line_and_keep_the_output() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    let long: String = (0..9_999).map(|_| "noise\n").chain(["E   ValueError: late"]).collect();
    for (count, outcome, output, expected) in [
        (1, "fail", "ImportError while importing test module '/r/test_a.py'.\nHint: make sure ...\nTraceback:\ntest_a.py:1: in <module>\n    import nope\nE   ModuleNotFoundError: No module named 'nope'",
            "ModuleNotFoundError: No module named 'nope'"),
        (1, "fail", "file /r/test_a.py, line 3\n  def test_a(missing):\nE       fixture 'missing' not found\n>       available fixtures: cache, capsys\n>       use 'pytest --fixtures [testpath]' for help on them.\n\n/r/test_a.py:3",
            "fixture 'missing' not found"),
        (2, "error", "    @pytest.fixture\n    def broken():\n>       raise RuntimeError(\"boom\")\nE       RuntimeError: boom\n\ntest_a.py:5: RuntimeError",
            "RuntimeError: boom"),
        (1, "fail", long.as_str(), "ValueError: late"),
        (1, "fail", "Traceback:\nno details", "pytest reported an error; see the output"),
    ] {
        let run = TestRun {
            reason: Some(Exit(1)), outcome: outcome.into(), output: String::new(), why: "file run failed".into(),
            duration_ms: 2, input_gap: 0, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None,
        };
        let mut reports = Reports::from([("one".into(), ("error".into(), output.into(), 1, BTreeSet::new()))]);
        if count == 2 {
            reports.insert("two".into(), ("pass".into(), String::new(), 1, BTreeSet::new()));
        }
        let runs = split(&cases.each_ref()[..count], reports, Some(1), run, None, false).unwrap();
        assert_eq!(runs[0].why, expected);
        assert!(!runs[0].why.contains('\n') && runs[0].why.len() < 100);
        assert_eq!(runs[0].output, output);
        if count == 2 {
            assert_eq!(runs[1].why, "");
        }
    }
}

#[test]
fn split_stores_a_reported_skip_as_skipped() {
    let case = TestCase {
        id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() },
    };
    for (ran, code) in [("error", 1), ("pass", 0)] {
        let run = TestRun {
            reason: Some(Exit(code)), outcome: ran.into(), output: String::new(), why: "file run failed".into(),
            duration_ms: 1, input_gap: 0, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None,
        };
        let mut reports = Reports::new();
        reports.insert("test".into(), ("skipped".into(), String::new(), 1, BTreeSet::new()));
        let runs = split(&[&case], reports, Some(code), run, None, false).unwrap();
        let actual: Vec<_> = runs.iter().map(|r| (r.outcome.as_str(), r.reason.clone(), r.why.as_str())).collect();
        assert_eq!(actual, [("skipped", Some(Reported), "")], "{ran}");
    }
}

#[test]
fn split_keeps_a_complete_run_that_ended_as_the_bound_passed() {
    let cases = ["one", "two"].map(|node| TestCase {
        id: format!("pytest:{node}"), runner: "pytest".into(), kind: TestKind::Pytest { node: node.into() },
    });
    for ended_early in [false, true] {
        let run = TestRun {
            reason: Some(Reported), outcome: "pass".into(), output: String::new(), why: String::new(),
            duration_ms: 2, input_gap: 0, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None,
        };
        let reports = ["one", "two"].into_iter()
            .map(|node| (node.into(), ("pass".into(), String::new(), 1, BTreeSet::new()))).collect();
        let runs = split(&cases.each_ref(), reports, Some(0), run, Some(StopKind::Bound), ended_early).unwrap();
        assert_eq!(runs.iter().map(|r| r.outcome.as_str()).collect::<Vec<_>>(), ["pass", "pass"], "{ended_early}");
    }
}
