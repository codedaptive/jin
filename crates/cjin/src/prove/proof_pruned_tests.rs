// codechi:test zut
use super::{bound::Bound, proof_pruned::proof_pruned};
use cjin_procedure::{Proved, PruneCut};
use cjin_cases::ToolFault;
use cjin_report::{BoundLeft, Report, StopKind as ReportStopKind};
use std::collections::BTreeSet;
use cjin_runner::{RunFault, StopKind};
use std::time::{Duration, Instant};

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn only_a_bound_cut_checks_for_a_later_signal() {
    let told = Err(RunFault::Stopped(StopKind::Ended, String::new()));
    let saved = "Jin was told to stop; it ended 0 runs and launched nothing more. What finished is saved.";
    let mut failures = Vec::new();
    for (row, pruned, signal, exit, expected, expected_exit, line, kept) in [
        ("pruned", Ok(()), STOPPED, 0, Ok(()), 0, None, None),
        ("told", Err(PruneCut::Told), STOPPED, 0, told, 0, None, None),
        ("bound, running", Err(PruneCut::Bound), RUNNING, 0, Ok(()), 0, None, None),
        ("bound, then told to stop", Err(PruneCut::Bound), STOPPED, 0, Ok(()), 5, Some(saved), Some(true)),
        ("bound, exit 1", Err(PruneCut::Bound), RUNNING, 1, Ok(()), 1, None, None),
    ] {
        let bound = Bound::new(None, Instant::now()).with_stop(signal);
        let proved = Proved { launched: 1, stopped: 0, ..Default::default() };
        let mut report = Report { exit, remaining: 0, findings: vec![], ..Default::default() };
        let ended = proof_pruned(pruned, &mut report, &bound, &proved, false);
        if ended != expected || report.exit != expected_exit || report.remaining != 0 || !report.findings.is_empty()
            || !report.faults.is_empty() || report.refusal.is_some() || report.stop_line.as_deref() != line || report.stop_kept != kept
        {
            failures.push(format!("{row}: ended={ended:?}, exit={}, remaining={}, findings={:?}, faults={:?}, refusal={:?}, stop_line={:?}, stop_kept={:?}",
                report.exit, report.remaining, report.findings, report.faults, report.refusal, report.stop_line, report.stop_kept));
        }
    }
    for (row, remaining, saved_listing) in [
        ("late signal, work left, nothing saved", 1, false),
        ("late signal, work left, listing saved", 1, true),
        ("late signal, no work left", 0, false),
    ] {
        let mut bound = Bound::new(Some(Duration::from_secs(1)), Instant::now() - Duration::from_secs(2)).with_stop(STOPPED);
        bound.stop_requested_at = || Some(Instant::now());
        let bound_line = "the bound passed; tests left: py:z/test_a.py::test_a (1).";
        let mut report = Report {
            exit: if remaining == 0 { 0 } else if saved_listing { 5 } else { 4 }, remaining,
            bound_left: BoundLeft { roots: vec![], tests: (0..remaining).map(|_| "py:z/test_a.py::test_a".into()).collect() },
            stop_line: (remaining > 0 && saved_listing).then(|| bound_line.to_owned()),
            stop_kind: if remaining > 0 && saved_listing { BTreeSet::from([ReportStopKind::Bound]) } else { BTreeSet::new() },
            faults: if remaining > 0 && !saved_listing { vec![ToolFault::new("no-progress", "a longer --within, or none")] } else { vec![] },
            ..Report::default()
        };
        let proved = Proved { launched: 1, stopped: 1, listings_saved: usize::from(saved_listing), ..Default::default() };
        assert!(proof_pruned(Err(PruneCut::Bound), &mut report, &bound, &proved, false).is_ok(), "{row}");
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
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
