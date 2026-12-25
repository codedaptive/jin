// codechi:test zut
use super::name_late;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use std::time::Instant;

#[test]
fn name_late_names_each_fault_and_cause_once_and_keeps_an_early_fault_early() {
    let git = || ToolFault::new("git", "retry");
    for (label, early, findings, causes, expected, marks, outranks) in [
        ("a late fault with its cause", None, vec![], vec!["boom"], vec!["boom"], vec!["git"], false),
        ("a cause met twice", None, vec![], vec!["boom", "boom"], vec!["boom"], vec!["git"], false),
        ("a cause already in findings", None, vec!["boom", "other"], vec!["boom"], vec!["boom", "other"], vec!["git"], false),
        ("a reason already early", Some(git()), vec![], vec!["boom"], vec!["boom"], vec![], true),
    ] {
        let mut report = Report {
            faults: early.into_iter().collect(), findings: findings.into_iter().map(String::from).collect(), ..Report::default()
        };
        let late = vec![LateFault { fault: git(), met: Instant::now() }];
        name_late(late, causes.into_iter().map(String::from).collect(), &mut report);
        assert_eq!(report.findings, expected, "{label}");
        assert_eq!(report.faults, [git()], "{label}");
        let late: Vec<&str> = report.late_faults.iter().map(|mark| mark.fault.reason.as_str()).collect();
        assert_eq!(late, marks, "{label}");
        assert_eq!(report.faults_outrank(), outranks, "{label}");
    }
}
