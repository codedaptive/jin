use crate::fault_line::fault_line;
use crate::internal_path::INTERNAL_PATH;

pub(crate) fn refusal_fault(report: &mut cjin_report::Report) {
    if !report.faults.is_empty() {
        return;
    }
    let Some(message) = report.refusal.as_mut() else {
        return;
    };
    if message.lines().any(fault_line) {
        return;
    }
    if !message.is_empty() && !message.ends_with('\n') {
        message.push('\n');
    }
    message.push_str(&format!("tool fault: internal; slower path: {INTERNAL_PATH}"));
}
