// codechi:test zut
use crate::restart_report::restart_report;
use cjin_cases::ToolFault;
use cjin_report::{Report, SlowerPath, SlowerReason, StopKind};
use std::time::Duration;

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
        stop_kind: Some(StopKind::Told),
        ..Report::default()
    };
    let result = restart_report(&mut report, |retry| {
        assert_eq!(retry.exit, 0);
        assert_eq!(retry.stop_line, None);
        assert_eq!(retry.stop_kind, None);
        assert!(retry.receipts.is_empty());
        assert!(retry.faults.is_empty());
        assert!(retry.findings.is_empty());
        assert!(retry.slower_paths.is_empty());
        retry.faults = vec![last.clone(), shared.clone()];
        retry.findings = vec!["after".into(), "both".into()];
        retry.slower_paths.push(after.clone());
        retry.exit = 1;
        retry.receipts.push("keep".into());
        "retried"
    });
    assert_eq!(result, "retried");
    assert_eq!(report.faults, [first, shared, last]);
    assert_eq!(report.findings, ["before", "both", "after"]);
    assert_eq!(report.slower_paths, [before, after]);
    assert_eq!(report.exit, 1);
    assert_eq!(report.receipts, ["keep"]);
    assert_eq!(report.stop_kind, None);
}
