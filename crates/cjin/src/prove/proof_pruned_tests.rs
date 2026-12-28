// codechi:test zut
use super::{bound::Bound, proof_pruned::proof_pruned};
use cjin_procedure::{Proved, PruneCut};
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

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
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
