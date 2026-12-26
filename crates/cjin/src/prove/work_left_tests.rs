// codechi:test zut
use super::{bound::Bound, work_left::work_left, ProveArgs};
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::{LateFault, Ran, Report, StopKind};
use std::collections::BTreeSet;
use std::time::Instant;

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn deadline_after_launch() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let git = ToolFault::new("git", "the same command once git answers");
    for (refusal, failed, remaining, faults, expected, expected_faults) in [
        (Some("refused"), true, 2, vec![], 1, vec![]),
        (Some("refused"), false, 2, vec![], 4, vec![ToolFault::internal()]),
        (None, false, 2, vec![git.clone()], 4, vec![git]),
        (None, true, 2, vec![], 1, vec![]),
        (None, false, 2, vec![], 5, vec![]),
        (None, false, 0, vec![], 5, vec![]),
    ] {
        let mut report = Report { refusal: refusal.map(str::to_owned), remaining, faults, ..Report::default() };
        if failed {
            report.ran.push(Ran {
                case: TestCase {
                    id: "py:test_a.py::test_a".into(), runner: "py".into(),
                    kind: TestKind::Pytest { node: "test_a.py::test_a".into() },
                },
                outcome: "fail".into(), reason: None, why_error: String::new(), seconds: 0.0, result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(),
                why: vec![], duration_ms: 0,
            });
        }
        let bound = Bound::new(None, Instant::now()).with_stop(RUNNING);
        work_left(&mut report, "git failed".into(), &args, &bound, 1);
        assert_eq!(report.exit, expected, "{refusal:?} failed={failed} remaining={remaining}");
        assert_eq!(report.faults, expected_faults, "{refusal:?} failed={failed} remaining={remaining}");
        if expected == 5 && remaining > 0 {
            assert_eq!(report.findings, ["git failed", &format!("{remaining} tests are left to run; repeat: cjin prove --level zut")]);
        } else {
            assert_eq!(report.findings, ["git failed"]);
        }
    }
    let cause = "Listing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let repeat = "2 tests are left to run; repeat: cjin prove --level zut";
    let saved = "Jin was told to stop; it ended 2 runs and launched nothing more. What finished is saved.";
    let bound_line = "the bound passed; tests left: py:z/test_b.py::test_b (1).";
    let bound_saved = "the bound passed; tests left: py:z/test_b.py::test_b (1). What finished is saved.";
    let mut failures = Vec::new();
    for (row, stop_line, expected_findings, expected_stop, expected_kind) in [
        ("a signal on the bound's cut", None, vec![cause, repeat], Some(saved), BTreeSet::from([StopKind::Told])),
        ("a signal after the bound line", Some(bound_line), vec![saved, cause, repeat], Some(bound_saved), BTreeSet::from([StopKind::Bound])),
    ] {
        let mut report = Report {
            remaining: 2, stop_line: stop_line.map(str::to_owned), stop_kind: stop_line.into_iter().map(|_| StopKind::Bound).collect(),
            ..Report::default()
        };
        let bound = Bound::new(None, Instant::now()).with_stop(STOPPED);
        work_left(&mut report, cause.into(), &args, &bound, 2);
        report.complete_ending(true, 2);
        if report.findings != expected_findings || report.stop_line.as_deref() != expected_stop
            || report.exit != 5 || report.stop_kind != expected_kind
        {
            failures.push(format!("{row}: findings={:?}, stop_line={:?}, exit={}, kind={:?}",
                report.findings, report.stop_line, report.exit, report.stop_kind));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    let row = "a late build fault leaves work";
    let mut report = Report { remaining: 2, ..Report::default() };
    report.add_late_fault(LateFault {
        fault: ToolFault::new("build-timeout", "a longer `[limits] build`"), met: Instant::now(),
    });
    work_left(&mut report, "git failed".into(), &args, &Bound::new(None, Instant::now()).with_stop(RUNNING), 1);
    assert_eq!(report.exit, 5, "{row}");
    assert_eq!(report.faults, [ToolFault::new("build-timeout", "a longer `[limits] build`")], "{row}");
    assert_eq!(report.findings, ["git failed", "2 tests are left to run; repeat: cjin prove --level zut"], "{row}");
    let text = report.text();
    let lines: Vec<_> = text.lines().collect();
    assert!(lines[..lines.len() - 1].contains(&"tool fault: build-timeout; slower path: a longer `[limits] build`"), "{row}: {text}");
    assert!(!lines.last().unwrap().starts_with("tool fault:"), "{row}: {text}");
    let row = "a late build fault with nothing left";
    let mut report = Report { remaining: 0, ..Report::default() };
    report.add_late_fault(LateFault {
        fault: ToolFault::new("build-timeout", "a longer `[limits] build`"), met: Instant::now(),
    });
    work_left(&mut report, "git failed".into(), &args, &Bound::new(None, Instant::now()).with_stop(RUNNING), 1);
    assert_eq!(report.exit, 5, "{row}");
    assert_eq!(report.faults, [ToolFault::new("build-timeout", "a longer `[limits] build`")], "{row}");
}
