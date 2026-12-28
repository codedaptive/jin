use crate::exit_one::exit_one;
use crate::found_failure::found_failure;
use cjin_report::Report;
use cjin_runner::RunFault;

pub(crate) fn ends_failed(report: &Report, result: &Result<(), RunFault>) -> bool {
    exit_one(report) || report.stop_kind.iter().any(|kind| kind.is_real()) || found_failure(result).is_some()
}
