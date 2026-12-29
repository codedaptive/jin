// codechi:test zut
use super::{bound::Bound, work_left::work_left};
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::{BoundLeft, LateFault, Ran, Report, StopKind};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn deadline_after_launch() {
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
        work_left(&mut report, "git failed".into(), &bound, 1);
        let expected_findings = if remaining == 0 {
            vec![]
        } else {
            vec!["git failed".to_owned()]
        };
        if report.exit != expected || report.faults != expected_faults || report.findings != expected_findings {
            failures.push(format!("{refusal:?} failed={failed} remaining={remaining}: exit={}, faults={:?}, findings={:?}",
                report.exit, report.faults, report.findings));
        }
    }
    let cause = "Listing b was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let saved = "Jin was told to stop; it ended 2 runs and launched nothing more. What finished is saved.";
    let bound_line = "the bound passed; tests left: py:z/test_b.py::test_b (1).";
    let bound_saved = "the bound passed; tests left: py:z/test_b.py::test_b (1). What finished is saved.";
    for (row, remaining, stop_line, total_unknown, expected_findings, expected_stop, expected_kind) in [
        ("a signal on the bound's cut", 2, None, false, vec![cause], Some(saved), BTreeSet::from([StopKind::Told])),
        ("a signal after the bound line", 2, Some(bound_line), false, vec![saved, cause], Some(bound_saved), BTreeSet::from([StopKind::Bound])),
        ("a signal with nothing left", 0, None, false, vec![], Some(saved), BTreeSet::from([StopKind::Told])),
        ("a signal after a bound that left nothing, with an unknown total", 0, None, true, vec![], Some(saved), BTreeSet::from([StopKind::Told])),
    ] {
        let mut report = Report {
            remaining, total_unknown, stop_line: stop_line.map(str::to_owned), stop_kind: stop_line.into_iter().map(|_| StopKind::Bound).collect(),
            bound_left: BoundLeft { roots: vec![], tests: (0..remaining).map(|n| format!("py:z/test_{n}.py::test_{n}")).collect() },
            ..Report::default()
        };
        let bound = Bound::new(None, Instant::now()).with_stop(STOPPED);
        work_left(&mut report, cause.into(), &bound, 2);
        report.complete_ending(true, 2);
        if report.findings != expected_findings || report.stop_line.as_deref() != expected_stop
            || report.exit != 5 || report.stop_kind != expected_kind
        {
            failures.push(format!("{row}: findings={:?}, stop_line={:?}, exit={}, kind={:?}",
                report.findings, report.stop_line, report.exit, report.stop_kind));
        }
    }
    for (row, remaining, saved_listing) in [
        ("late signal, work left, nothing saved", 1, false),
        ("late signal, work left, listing saved", 1, true),
        ("late signal, no work left", 0, false),
    ] {
        let mut bound = Bound::new(Some(Duration::from_secs(1)), Instant::now() - Duration::from_secs(2)).with_stop(STOPPED);
        bound.stop_requested_at = || Some(Instant::now());
        let mut report = Report {
            exit: if remaining == 0 { 0 } else if saved_listing { 5 } else { 4 }, remaining,
            bound_left: BoundLeft { roots: vec![], tests: (0..remaining).map(|_| "py:z/test_b.py::test_b".into()).collect() },
            stop_line: (remaining > 0 && saved_listing).then(|| bound_line.to_owned()),
            stop_kind: if remaining > 0 && saved_listing { BTreeSet::from([StopKind::Bound]) } else { BTreeSet::new() },
            faults: if remaining > 0 && !saved_listing { vec![ToolFault::new("no-progress", "a longer --within, or none")] } else { vec![] },
            ..Report::default()
        };
        work_left(&mut report, cause.into(), &bound, 2);
        let text = report.text();
        let told = text.find("Jin was told to stop;").unwrap_or_else(|| panic!("{row}: {text}"));
        if remaining == 0 {
            assert_eq!(report.exit, 5, "{row}: {text}");
            assert!(report.stop_line.as_deref().unwrap_or_default().starts_with("Jin was told to stop;"), "{row}: {text}");
            assert!(!text.contains("the bound passed") && !text.contains("no-progress"), "{row}: {text}");
        } else if saved_listing {
            assert_eq!(report.exit, 5, "{row}: {text}");
            assert!(told < text.rfind("the bound passed;").unwrap(), "{row}: {text}");
        } else {
            assert_eq!(report.exit, 4, "{row}: {text}");
            assert!(told < text.rfind("tool fault: no-progress").unwrap(), "{row}: {text}");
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
    work_left(&mut report, "git failed".into(), &Bound::new(None, Instant::now()).with_stop(RUNNING), 1);
    assert_eq!(report.exit, 5, "{row}");
    assert_eq!(report.faults, [ToolFault::new("build-timeout", "a longer `[limits] build`")], "{row}");
    assert_eq!(report.findings, ["git failed"], "{row}");
    let text = report.text();
    let lines: Vec<_> = text.lines().collect();
    assert!(lines[..lines.len() - 1].contains(&"tool fault: build-timeout; slower path: a longer `[limits] build`"), "{row}: {text}");
    assert!(!lines.last().unwrap().starts_with("tool fault:"), "{row}: {text}");
    let row = "a late build fault with nothing left";
    let mut report = Report { remaining: 0, ..Report::default() };
    report.add_late_fault(LateFault {
        fault: ToolFault::new("build-timeout", "a longer `[limits] build`"), met: Instant::now(),
    });
    work_left(&mut report, "git failed".into(), &Bound::new(None, Instant::now()).with_stop(RUNNING), 1);
    if report.exit != 4 || report.faults != [ToolFault::new("build-timeout", "a longer `[limits] build`")]
        || !report.findings.is_empty()
    {
        failures.push(format!("{row}: exit={}, faults={:?}, findings={:?}", report.exit, report.faults, report.findings));
    }
    for (row, total_unknown, bound_left, bound_left_unknown, expected_findings) in [
        ("an unlisted root with nothing counted", false,
            BoundLeft { roots: vec!["py:b".into()], tests: vec![] }, false,
            vec!["git failed"]),
        ("work left not yet known with nothing counted", false,
            BoundLeft::default(), true,
            vec!["git failed"]),
    ] {
        let mut report = Report { remaining: 0, total_unknown, bound_left, bound_left_unknown, ..Report::default() };
        work_left(&mut report, "git failed".into(), &Bound::new(None, Instant::now()).with_stop(RUNNING), 1);
        if report.exit != 5 || report.findings != expected_findings {
            failures.push(format!("{row}: exit={}, findings={:?}", report.exit, report.findings));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
