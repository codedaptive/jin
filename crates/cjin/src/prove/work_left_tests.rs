// codechi:test zut
use super::{bound::Bound, work_left::work_left, ProveArgs};
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::{BoundLeft, LateFault, Ran, Report, StopKind};
use std::collections::BTreeSet;
use std::time::Instant;

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn deadline_after_launch() {
    let args = ProveArgs::parse(&["--level", "zut"].map(String::from)).unwrap();
    let git = ToolFault::new("git", "the same command once git answers");
    let mut failures = Vec::new();
    for (refusal, failed, remaining, faults, expected, expected_faults) in [
        (Some("refused"), true, 2, vec![], 1, vec![]),
        (Some("refused"), false, 2, vec![], 4, vec![ToolFault::internal()]),
        (None, false, 2, vec![git.clone()], 4, vec![git]),
        (None, true, 2, vec![], 1, vec![]),
        (None, false, 2, vec![], 5, vec![]),
        (None, false, 0, vec![], 0, vec![]),
        (None, true, 0, vec![], 1, vec![]),
    ] {
        let mut report = Report {
            refusal: refusal.map(str::to_owned), remaining, faults,
            bound_left: BoundLeft { roots: vec![], tests: (0..remaining).map(|n| format!("py:z/test_{n}.py::test_{n}")).collect() },
            ..Report::default()
        };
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
        let expected_findings = if remaining == 0 {
            vec![]
        } else if expected == 5 {
            vec!["git failed".to_owned(), format!("{remaining} tests are left to run; repeat: cjin prove --level zut")]
        } else {
            vec!["git failed".to_owned()]
        };
        if report.exit != expected || report.faults != expected_faults || report.findings != expected_findings {
            failures.push(format!("{refusal:?} failed={failed} remaining={remaining}: exit={}, faults={:?}, findings={:?}",
                report.exit, report.faults, report.findings));
        }
    }
    let cause = "Listing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let repeat = "2 tests are left to run; repeat: cjin prove --level zut";
    let saved = "Jin was told to stop; it ended 2 runs and launched nothing more. What finished is saved.";
    let bound_line = "the bound passed; tests left: py:z/test_b.py::test_b (1).";
    let bound_saved = "the bound passed; tests left: py:z/test_b.py::test_b (1). What finished is saved.";
    for (row, remaining, stop_line, total_unknown, expected_findings, expected_stop, expected_kind) in [
        ("a signal on the bound's cut", 2, None, false, vec![cause, repeat], Some(saved), BTreeSet::from([StopKind::Told])),
        ("a signal after the bound line", 2, Some(bound_line), false, vec![saved, cause, repeat], Some(bound_saved), BTreeSet::from([StopKind::Bound])),
        ("a signal with nothing left", 0, None, false, vec![], Some(saved), BTreeSet::from([StopKind::Told])),
        ("a signal after a bound that left nothing, with an unknown total", 0, None, true, vec!["how many tests are left to run is not yet known; repeat: cjin prove --level zut"], Some(saved), BTreeSet::from([StopKind::Told])),
    ] {
        let mut report = Report {
            remaining, total_unknown, stop_line: stop_line.map(str::to_owned), stop_kind: stop_line.into_iter().map(|_| StopKind::Bound).collect(),
            bound_left: BoundLeft { roots: vec![], tests: (0..remaining).map(|n| format!("py:z/test_{n}.py::test_{n}")).collect() },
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
    let row = "a late build fault leaves work";
    let mut report = Report {
        remaining: 2,
        bound_left: BoundLeft { roots: vec![], tests: vec!["py:z/test_b.py::test_b".into(), "py:z/test_c.py::test_c".into()] },
        ..Report::default()
    };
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
    if report.exit != 4 || report.faults != [ToolFault::new("build-timeout", "a longer `[limits] build`")]
        || !report.findings.is_empty()
    {
        failures.push(format!("{row}: exit={}, faults={:?}, findings={:?}", report.exit, report.faults, report.findings));
    }
    for (row, total_unknown, bound_left, expected_findings) in [
        ("an unlisted root with nothing counted", false,
            BoundLeft { roots: vec!["py:b".into()], tests: vec![] },
            vec!["git failed", "how many tests are left to run is not yet known; repeat: cjin prove --level zut"]),
    ] {
        let mut report = Report { remaining: 0, total_unknown, bound_left, ..Report::default() };
        work_left(&mut report, "git failed".into(), &args, &Bound::new(None, Instant::now()).with_stop(RUNNING), 1);
        if report.exit != 5 || report.findings != expected_findings {
            failures.push(format!("{row}: exit={}, findings={:?}", report.exit, report.findings));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
