use crate::wide_reason::TING;
use cjin_cases::ToolFault;
use cjin_report::Report;

pub(crate) fn record_fault(report: &mut Report, error: &str) {
    let text = error.trim_start_matches(TING);
    if text.starts_with("1:") || cjin_store::Unusable::of(error).is_some() {
        return;
    }
    report.add_fault(ToolFault::from_text(text).unwrap_or_else(ToolFault::internal));
    if let Some(line) = text.strip_prefix("4:").unwrap_or(text).trim_start_matches(TING).lines().next() {
        if !report.findings.iter().any(|finding| finding == line) {
            report.findings.push(line.to_owned());
        }
    }
}
