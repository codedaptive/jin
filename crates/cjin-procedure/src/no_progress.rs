use crate::bound_line::bound_line;
use crate::nothing_saved::NOTHING_SAVED;
use cjin_cases::{ToolFault, NO_PROGRESS};
use cjin_report::{Report, StopKind};

pub(crate) fn no_progress(stop: StopKind, head: Option<&str>, reason: &str, launched: usize, report: &mut Report) {
    let outranked = report.exit == 1 || report.stop_kind.iter().any(|kind| kind.is_real());
    let finding_only = outranked && stop == StopKind::Bound;
    if let Some(head) = head {
        report.total_unknown = true;
        report.hold_ending(bound_line(head, reason, launched, !finding_only, report));
        if outranked && !finding_only {
            report.stop_kind.insert(stop);
        }
    } else if !reason.is_empty() {
        report.add_finding(reason.to_owned());
    }
    if finding_only {
        return;
    }
    report.findings.push(format!("{launched}{NOTHING_SAVED}"));
    report.add_fault(ToolFault::new(NO_PROGRESS, "a longer --within, or none"));
    if !outranked {
        report.exit = 4;
    }
}
