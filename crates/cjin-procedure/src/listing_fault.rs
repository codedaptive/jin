use cjin_report::Report;

pub(crate) fn listing_fault(report: &mut Report, source: &str, message: &str) {
    let fault = cjin_cases::ToolFault::from_text(message);
    let message = message.strip_prefix("4:").unwrap_or(message).trim();
    let cause = if fault.is_some() {
        message.rsplit_once('\n').map_or("", |(cause, _)| cause.trim())
    } else {
        message
    };
    report.add_fault(fault.unwrap_or_else(cjin_cases::ToolFault::internal));
    let finding = format!("{source}: {cause}");
    if !report.findings.contains(&finding) {
        report.findings.push(finding);
    }
}
