// codechi:test zut
use super::unsaid_faults::unsaid_faults;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use std::time::Instant;

#[test]
fn returns_only_late_faults_no_text_says() {
    for (row, early, late, said, expected) in [
        ("none", false, false, vec![], vec![]),
        ("an early fault is never returned", true, false, vec![], vec![]),
        ("one late unsaid", false, true, vec![], vec!["tool fault: build-timeout; slower path: b"]),
        ("early and late", true, true, vec![], vec!["tool fault: build-timeout; slower path: b"]),
        ("late said in the error", false, true, vec!["error\ntool fault: build-timeout; slower path: b"], vec![]),
        ("late said in the second text", false, true, vec!["first text", "earlier\ntool fault: build-timeout; slower path: b"], vec![]),
    ] {
        let mut report = Report::default();
        if early {
            report.add_fault(ToolFault::new("git", "g"));
        }
        if late {
            report.add_late_fault(LateFault { fault: ToolFault::new("build-timeout", "b"), met: Instant::now() });
        }
        assert_eq!(unsaid_faults(&report, &said), expected, "{row}");
    }
}
