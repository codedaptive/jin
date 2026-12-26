use crate::ting_not_ready::ting_not_ready;
use crate::ting_not_ready_nothing_run::TING_NOT_READY_NOTHING_RUN;
use crate::wide_reason::TING;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

pub(crate) fn later_placement_error(
    error: &RunFault, met: Instant, report: &mut Report, causes: &mut Vec<String>,
) -> Option<(StopKind, String)> {
    let text = match error {
        RunFault::Stopped(StopKind::Bound, _) => return None,
        RunFault::Stopped(kind, text) => return Some((*kind, text.clone())),
        RunFault::Failed(text) => text.strip_prefix(TING).unwrap_or(text),
    };
    let (fault, cause) = match ToolFault::from_text(text) {
        Some(fault) => (fault, ToolFault::cause(text)),
        None => (ting_not_ready(), Some(format!("{TING_NOT_READY_NOTHING_RUN}: {text}"))),
    };
    report.add_late_fault(LateFault { fault, met });
    if let Some(cause) = cause {
        report.add_finding(cause.clone());
        causes.push(cause);
    }
    None
}
