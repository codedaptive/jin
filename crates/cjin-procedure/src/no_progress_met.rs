use cjin_cases::NO_PROGRESS;
use cjin_report::Report;

pub(crate) fn no_progress_met(report: &Report) -> bool {
    report.faults.iter().any(|fault| fault.reason == NO_PROGRESS)
}
