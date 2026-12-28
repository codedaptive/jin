use cjin_cases::STORE_NOT_READY;
use cjin_report::Report;

pub(crate) fn ending_kept(report: &Report, store_failed: bool, refused: bool) -> bool {
    !refused
        && !store_failed
        && report.stop_kept.unwrap_or_else(|| !report.faults.iter().any(|fault| fault.reason == STORE_NOT_READY))
}
