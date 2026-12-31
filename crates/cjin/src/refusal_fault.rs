use crate::fault_line::fault_line;
use crate::internal_path::INTERNAL_PATH;

pub(crate) fn refusal_fault(report: &mut cjin_report::Report) {
    if !report.faults.is_empty() {
        return;
    }
    let Some(shown) = report.shown_refusal() else {
        return;
    };
    if shown.lines().any(fault_line) {
        return;
    }
    let message = report.refusal.get_or_insert_default();
    if !message.is_empty() && !message.ends_with('\n') {
        message.push('\n');
    }
    message.push_str(&format!("tool fault: internal; slower path: {INTERNAL_PATH}"));
}
