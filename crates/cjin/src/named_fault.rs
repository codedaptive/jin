use cjin_cases::ToolFault;
use cjin_report::Report;

pub(crate) fn named_fault(report: &mut Report) {
    if report.exit != 4 || report.faults_outrank() {
        return;
    }
    let refusal = report.shown_refusal();
    if refusal.is_none() && !report.faults.is_empty() {
        return;
    }
    report.add_fault(
        refusal.as_deref()
            .and_then(|refusal| refusal.lines().rev().find_map(ToolFault::from_text))
            .unwrap_or_else(ToolFault::internal),
    );
}
