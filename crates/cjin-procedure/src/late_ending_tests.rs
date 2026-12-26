// codechi:test zut
use crate::late_ending::late_ending;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use std::time::Instant;

const TOLD: &str = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";

#[test]
fn a_told_stop_ends_five_on_its_line_unless_a_fault_outranks_it() {
    let git = || ToolFault::new("git", "run tests");
    for (label, fault, late, told, exit, stop_line) in [
        ("no fault, not told", None, None, false, 0, None),
        ("an outranking fault, told", Some(git()), None, true, 4, None),
        ("no fault, told", None, None, true, 5, Some(TOLD)),
        ("a late fault, told", None, Some(git()), true, 5, Some(TOLD)),
        ("a late fault, not told", None, Some(git()), false, 0, None),
    ] {
        let mut report = Report::default();
        if let Some(fault) = fault {
            report.add_fault(fault);
        }
        if let Some(fault) = late {
            report.add_late_fault(LateFault { fault, met: Instant::now() });
        }
        assert_eq!(late_ending(&mut report, told), exit, "{label}");
        assert_eq!(report.stop_line.as_deref(), stop_line, "{label}");
    }
}
