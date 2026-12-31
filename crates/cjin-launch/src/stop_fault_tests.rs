// codechi:test zut
use super::stop_fault;
use cjin_report::Report;
use cjin_runner::{MetFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn stop_fault_classifies_faults_and_keeps_the_finding() {
    let t0 = Instant::now();
    let at = |seconds| t0 + Duration::from_secs(seconds);
    let mut failed = Vec::new();
    for (label, stop, bound, stop_at, met, faults, late, outrank, findings) in [
        ("before bound", StopKind::Bound, Some(10), None, Some(5), vec!["internal"], vec![], true, vec!["x: x go: wait failed"]),
        ("at bound", StopKind::Bound, Some(10), None, Some(10), vec!["internal"], vec![("internal", 10)], false, vec!["x: x go: wait failed"]),
        ("before ended", StopKind::Ended, None, Some(10), Some(5), vec!["internal"], vec![], true, vec!["x: x go: wait failed"]),
        ("missing stop instant", StopKind::Ended, None, None, Some(5), vec!["internal"], vec![("internal", 5)], false, vec!["x: x go: wait failed"]),
        ("no fault", StopKind::Bound, Some(10), None, None, vec![], vec![], false, vec![]),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut report = Report::default();
            let fault = met.map(|seconds| MetFault::new("x", "x go", "wait failed", "internal", at(seconds)));
            stop_fault(fault, stop, bound.map(at), stop_at.map(at), &mut report);
            assert_eq!(report.faults.iter().map(|f| f.reason.as_str()).collect::<Vec<_>>(), faults, "{label}");
            assert_eq!(report.late_faults.iter().map(|f| (f.fault.reason.as_str(), f.met)).collect::<Vec<_>>(),
                late.into_iter().map(|(reason, seconds)| (reason, at(seconds))).collect::<Vec<_>>(), "{label}");
            assert_eq!(report.faults_outrank(), outrank, "{label}");
            assert_eq!(report.findings, findings, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
