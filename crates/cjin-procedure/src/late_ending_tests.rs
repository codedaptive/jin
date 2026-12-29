// codechi:test zut
use crate::late_ending::late_ending;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report, StopKind};
use std::collections::BTreeSet;
use std::time::Instant;

const TOLD: &str = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";
const TOLD_BEFORE_STOP: &str = "Jin was told to stop; it ended 0 runs and launched nothing more.";

#[test]
fn a_told_stop_ends_five_on_its_line_unless_a_stop_or_fault_outranks_it() {
    let git = || ToolFault::new("git", "run tests");
    for (label, fault, late, told, unproven, exit, stop_line, kinds, findings) in [
        ("no fault, not told", None, None, false, false, 0, None, vec![], vec![]),
        ("an outranking fault, told", Some(git()), None, true, false, 4, None, vec![StopKind::Told], vec![TOLD_BEFORE_STOP]),
        ("no fault, told", None, None, true, false, 5, Some(TOLD), vec![StopKind::Told], vec![]),
        ("a late fault, told", None, Some(git()), true, false, 5, Some(TOLD), vec![StopKind::Told], vec![]),
        ("not proven, not told", None, None, false, true, 1, None, vec![], vec![]),
        ("not proven, told", None, Some(git()), true, true, 1, None, vec![StopKind::Told], vec![TOLD_BEFORE_STOP]),
    ] {
        let mut report = Report { told, ..Report::default() };
        if let Some(fault) = fault {
            report.add_fault(fault);
        }
        if let Some(fault) = late {
            report.add_late_fault(LateFault { fault, met: Instant::now() });
        }
        late_ending(&mut report, unproven);
        assert_eq!(report.exit, exit, "{label}");
        assert_eq!(report.stop_line.as_deref(), stop_line, "{label}");
        assert_eq!(report.stop_kind, BTreeSet::from_iter(kinds), "{label}");
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), findings, "{label}");
        assert!(report.findings.is_empty(), "{label}");
    }
}
