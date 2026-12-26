// codechi:test zut
use crate::late_ending::late_ending;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use std::time::Instant;

#[test]
fn a_late_fault_ends_five_on_the_line_of_what_stopped_the_call() {
    let git = || ToolFault::new("git", "run tests");
    for (label, fault, late, told, exit, stop_line) in [
        ("no faults", None, None, false, 0, None),
        ("an outranking fault", Some(git()), None, false, 4, None),
        ("a late fault, told", None, Some(git()), true, 5,
            Some("Jin was told to stop; 0 runs ended. Run the same command again to do the work.")),
        ("a late fault, bound", None, Some(git()), false, 5, Some("the bound passed.")),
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
