// codechi:test zut
use crate::restart_report::restart_report;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report, SlowerPath, SlowerReason, StopKind};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

fn meet(report: &mut Report, base: Instant, met: &[(&str, Option<u64>)]) {
    for (path, late) in met {
        let fault = ToolFault { paths: vec![(*path).into()], ..ToolFault::new("git", "retry") };
        match late {
            Some(seconds) => report.add_late_fault(LateFault { fault, met: base + Duration::from_secs(*seconds) }),
            None => report.add_fault(fault),
        }
    }
}

#[test]
fn a_late_fault_stays_late_across_a_restart_unless_the_other_side_met_it_early() {
    let base = Instant::now();
    for (label, before, during, paths, late, outranks) in [
        ("late before the restart", vec![("a.rs", Some(5)), ("b.rs", Some(7))], vec![], vec!["a.rs", "b.rs"], vec![5_u64], false),
        ("late during the retry", vec![], vec![("a.rs", Some(5)), ("b.rs", Some(7))], vec!["a.rs", "b.rs"], vec![5], false),
        ("late on both sides", vec![("a.rs", Some(5))], vec![("b.rs", Some(3))], vec!["a.rs", "b.rs"], vec![3], false),
        ("early before, late during", vec![("a.rs", None)], vec![("b.rs", Some(5))], vec!["a.rs", "b.rs"], vec![], true),
        ("late before, early during", vec![("a.rs", Some(5))], vec![("b.rs", None)], vec!["a.rs", "b.rs"], vec![], true),
    ] {
        let mut report = Report::default();
        meet(&mut report, base, &before);
        restart_report(&mut report, |retry| meet(retry, base, &during));
        assert_eq!(report.faults.len(), 1, "{label}");
        assert_eq!(report.faults[0].paths, paths, "{label}");
        let marks: Vec<u64> = report.late_faults.iter().map(|mark| mark.met.duration_since(base).as_secs()).collect();
        assert_eq!(marks, late, "{label}");
        assert_eq!(report.faults_outrank(), outranks, "{label}");
    }
}

#[test]
fn retry_starts_fresh_and_keeps_diagnostics_in_first_seen_order() {
    let first = ToolFault::new("ting-not-ready", "retry");
    let shared = ToolFault::new("store-not-ready", "prune");
    let last = ToolFault::internal();
    let before = SlowerPath { reason: SlowerReason::TingNotReady, met: Duration::from_secs(1) };
    let after = SlowerPath { reason: SlowerReason::StoreUnusable, met: Duration::from_secs(2) };
    let mut report = Report {
        faults: vec![first.clone(), shared.clone()],
        findings: vec!["before".into(), "both".into()],
        slower_paths: vec![before.clone()],
        exit: 4,
        receipts: vec!["discard".into()],
        stop_line: Some("Jin was told to stop".into()),
        stop_kind: BTreeSet::from([StopKind::Told]),
        bound_left: cjin_report::BoundLeft { roots: vec!["py:before".into()], tests: vec!["py:before::test".into()] },
        ..Report::default()
    };
    report.hold_ending("Jin was told to stop; it ended 1 run and launched nothing more.".into());
    let result = restart_report(&mut report, |retry| {
        assert_eq!(retry.exit, 0);
        assert_eq!(retry.stop_line, None);
        assert_eq!(retry.stop_kind, BTreeSet::new());
        assert!(retry.receipts.is_empty());
        assert!(retry.faults.is_empty());
        assert!(retry.findings.is_empty());
        assert!(retry.slower_paths.is_empty());
        retry.faults = vec![last.clone(), shared.clone()];
        retry.add_finding("after".into());
        retry.hold_ending("the bound passed; work remains.".into());
        retry.add_finding("both".into());
        retry.slower_paths.push(after.clone());
        retry.exit = 1;
        retry.receipts.push("keep".into());
        retry.bound_left = cjin_report::BoundLeft { roots: vec!["py:retry".into()], tests: vec!["py:retry::test".into()] };
        "retried"
    });
    assert_eq!(result, "retried");
    assert_eq!(report.faults, [first, shared, last]);
    assert_eq!(report.findings, ["before", "both", "after"]);
    assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [
        "before", "both", "Jin was told to stop; it ended 1 run and launched nothing more.",
        "after", "the bound passed; work remains.",
    ]);
    assert_eq!(report.slower_paths, [before, after]);
    assert_eq!(report.exit, 1);
    assert_eq!(report.receipts, ["keep"]);
    assert_eq!(report.stop_kind, BTreeSet::new());
    assert_eq!(report.bound_left, cjin_report::BoundLeft { roots: vec!["py:retry".into()], tests: vec!["py:retry::test".into()] });
}
