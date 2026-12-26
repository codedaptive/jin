use crate::stop_of::stop_of;
use crate::ting_not_ready::ting_not_ready;
use crate::ting_not_ready_nothing_run::TING_NOT_READY_NOTHING_RUN;
use crate::wide_reason::TING;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report, StopKind};
use std::time::Instant;

pub(crate) fn later_placement_error(
    error: &str, met: Instant, report: &mut Report, causes: &mut Vec<String>,
) -> Option<String> {
    if stop_of(error) == Some(StopKind::Told) {
        return Some(error.to_owned());
    }
    let text = error.strip_prefix(TING).unwrap_or(error);
    let (fault, cause) = match ToolFault::from_text(text) {
        Some(fault) => (fault, ToolFault::cause(text)),
        None => (ting_not_ready(), Some(format!("{TING_NOT_READY_NOTHING_RUN}: {text}"))),
    };
    report.add_late_fault(LateFault { fault, met });
    if let Some(cause) = cause {
        if !report.findings.contains(&cause) {
            report.findings.push(cause.clone());
        }
        causes.push(cause);
    }
    None
}
