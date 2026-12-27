use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use cjin_runner::RunFault;
use std::time::Instant;

pub(super) fn late_fault(ended: Result<(), RunFault>, report: &mut Report) {
    let Err(RunFault::Failed(text)) = ended else { return };
    let (fault, cause) = match cjin_cases::fault_and_cause(&text) {
        Some(split) => split,
        None => (ToolFault::internal(), Some(text.strip_prefix("4:").unwrap_or(&text).to_owned())),
    };
    report.add_late_fault(LateFault { fault, met: Instant::now() });
    if let Some(cause) = cause {
        report.add_finding(cause);
    }
}
