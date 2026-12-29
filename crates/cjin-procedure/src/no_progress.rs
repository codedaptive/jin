use crate::bound_line::bound_line;
use crate::nothing_saved::NOTHING_SAVED;
use cjin_cases::{ToolFault, NO_PROGRESS};
use cjin_report::{Report, StopKind};

pub(crate) fn no_progress(stop: StopKind, head: Option<&str>, reason: &str, launched: usize, report: &mut Report) {
    let outranked = report.exit == 1 || report.stop_kind.iter().any(|kind| kind.is_real());
    let finding_only = outranked && stop == StopKind::Bound;
    let line = head.map(|head| bound_line(head, reason, launched, !finding_only, report));
    if line.is_none() && !reason.is_empty() && !report.findings.iter().any(|finding| finding == reason) {
        report.findings.push(reason.to_owned());
    }
    report.total_unknown |= line.is_some();
    if finding_only {
        report.findings.extend(line);
        return;
    }
    if outranked {
        if let Some(line) = line {
            report.stop_kind.insert(stop);
            report.findings.push(line);
        }
    } else {
        report.findings.extend(line);
    }
    report.findings.push(format!("{launched}{NOTHING_SAVED}"));
    report.add_fault(ToolFault::new(NO_PROGRESS, "a longer --within, or none"));
    if !outranked {
        report.exit = 4;
    }
}
