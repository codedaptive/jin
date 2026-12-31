use crate::wide_reason::TING;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use std::time::Instant;

pub(crate) fn record_fault(report: &mut Report, error: &str, late: Option<Instant>) {
    let text = error.trim_start_matches(TING);
    if text.starts_with("1:") || cjin_store::Unusable::of(error).is_some() {
        return;
    }
    let fault = ToolFault::from_text(text).unwrap_or_else(ToolFault::internal);
    match late {
        Some(met) => report.add_late_fault(LateFault { fault, met }),
        None => report.add_fault(fault),
    }
    if let Some(line) = text.strip_prefix("4:").unwrap_or(text).trim_start_matches(TING).lines().next() {
        if !report.findings.iter().any(|finding| finding == line) {
            report.findings.push(line.to_owned());
        }
    }
}
