use crate::ting_fallback::ting_fallback;
use crate::wide_reason::TING;
use cjin_cases::fault_and_cause;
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
    let (fault, cause) = fault_and_cause(text).unwrap_or_else(|| ting_fallback(text));
    report.add_late_fault(LateFault { fault, met });
    if let Some(cause) = cause {
        report.add_finding(cause.clone());
        causes.push(cause);
    }
    None
}
