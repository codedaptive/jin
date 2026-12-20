use cjin_cases::ToolFault;

pub(crate) fn refusal_fault(report: &mut cjin_report::Report) {
    if report.exit == 3 {
        report.exit = 4;
    }
    let Some(message) = report.refusal.as_mut() else {
        return;
    };
    if message.lines().any(|line| line.starts_with("tool fault:")) {
        return;
    }
    let fault = ToolFault::internal();
    *message = if message.is_empty() {
        fault.line()
    } else {
        fault.error(message.strip_suffix('\n').unwrap_or(message))["4:".len()..].to_owned()
    };
}
