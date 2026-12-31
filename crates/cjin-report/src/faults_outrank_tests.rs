// codechi:test zut
use crate::{LateFault, Report};
use cjin_cases::ToolFault;
use std::time::Instant;

#[test]
fn faults_outrank() {
    let at = Instant::now();
    for (row, early, late, expected) in [
        ("no faults", None, None, false),
        ("only early", Some("git"), None, true),
        ("only late", None, Some("git"), false),
        ("one early, one late", Some("build"), Some("git"), true),
    ] {
        let mut report = Report::default();
        if let Some(reason) = early {
            report.add_fault(ToolFault::new(reason, "run it"));
        }
        if let Some(reason) = late {
            report.add_late_fault(LateFault { fault: ToolFault::new(reason, "run it"), met: at });
        }
        assert_eq!(report.faults_outrank(), expected, "{row}");
    }
}
