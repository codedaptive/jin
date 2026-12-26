// codechi:test zut
use super::{meet_report, FaultMet, FaultsMet};
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report, SlowerPath, SlowerReason};
use std::time::{Duration, Instant};

fn slower(reason: SlowerReason) -> Report {
    Report { slower_paths: vec![SlowerPath { reason, met: Duration::from_secs(90) }], ..Report::default() }
}

#[test]
fn every_fault_a_report_holds_is_met() {
    let started = Instant::now();
    let mut late = Report::default();
    late.add_late_fault(LateFault { fault: ToolFault::new("git", "again"), met: started + Duration::from_secs(7) });
    let mut early_and_late = Report::default();
    early_and_late.add_fault(ToolFault::new("tool-missing", "install"));
    early_and_late.add_late_fault(LateFault { fault: ToolFault::new("git", "again"), met: started + Duration::from_secs(7) });
    let mut late_and_finding = Report::default();
    late_and_finding.add_late_fault(LateFault { fault: ToolFault::new("git", "again"), met: started + Duration::from_secs(7) });
    late_and_finding.findings.push("tool fault: git; slower path: again".into());
    for (case, report, expected) in [
        ("a late fault keeps the moment it was met", late, &[("ccjin", "git", 7)][..]),
        ("an early and a late fault", early_and_late, &[("ccjin", "tool-missing", 200), ("ccjin", "git", 7)]),
        ("a late fault also said in a finding keeps the earlier moment", late_and_finding, &[("ccjin", "git", 7)]),
        (
            "two faults before a failing test ends the call",
            Report {
                exit: 1,
                faults: vec![ToolFault::new("git", "again"), ToolFault::new("ting-not-ready", "wait")],
                ..Report::default()
            },
            &[("ccjin", "git", 200), ("ccting", "ting-not-ready", 200)][..],
        ),
        ("no fault", Report { exit: 1, ..Report::default() }, &[]),
        ("untraced", slower(SlowerReason::Untraced), &[("ccjin", "untraced", 90)]),
        ("Ting not ready", slower(SlowerReason::TingNotReady), &[("ccting", "ting-not-ready", 90)]),
        ("check deadline", slower(SlowerReason::CheckDeadline), &[("ccjin", "check-deadline", 90)]),
        (
            "a fault gone around and then ended on keeps its first moment",
            Report { faults: vec![ToolFault::new("ting-not-ready", "wait")], ..slower(SlowerReason::TingNotReady) },
            &[("ccting", "ting-not-ready", 90)],
        ),
        (
            "said in the refusal and a finding",
            Report {
                refusal: Some("4:cause\ntool fault: usage; slower path: cjin --help".into()),
                findings: vec!["plain".into(), "tool fault: git; slower path: again".into()],
                ..Report::default()
            },
            &[("ccjin", "usage", 200), ("ccjin", "git", 200)],
        ),
    ] {
        let faults = FaultsMet::new();
        meet_report(&faults, &report, Duration::from_secs(200), started);
        let expected: Vec<_> = expected.iter().map(|&(tool, reason, seconds)| FaultMet {
            tool,
            reason: reason.into(),
            subject: None,
            met: Duration::from_secs(seconds),
        }).collect();
        assert_eq!(faults.take(), expected, "{case}");
    }
}

#[test]
#[ignore = "owed to core: cjin-report slower_reason_word.rs:7 returns store-unusable, 13.1 says store-not-ready"]
fn store_unusable_is_logged_as_store_not_ready() {
    let faults = FaultsMet::new();
    meet_report(&faults, &slower(SlowerReason::StoreUnusable), Duration::from_secs(200), Instant::now());
    assert_eq!(faults.take(), [FaultMet {
        tool: "ccjin",
        reason: "store-not-ready".into(),
        subject: None,
        met: Duration::from_secs(90),
    }]);
}

#[test]
#[ignore = "untraced programs reach the report as data with runners fault-reaches-report-2"]
fn untraced_programs_each_get_a_line() {
    let started = Instant::now();
    let mut report = Report::default();
    report.add_slower_path(SlowerReason::Untraced, Duration::from_secs(30));
    let faults = FaultsMet::new();
    meet_report(&faults, &report, Duration::from_secs(200), started);
    let untraced: Vec<_> = faults.take().into_iter().filter(|fault| fault.reason == "untraced").collect();
    assert!(untraced.len() >= 2);
    assert!(untraced.iter().all(|fault| fault.subject.is_some()));
}
