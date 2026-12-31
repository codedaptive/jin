use cjin_cases::{ToolFault, STORE_NOT_READY};
use cjin_report::Report;
use cjin_runner::RunFault;

pub(crate) fn results_kept(report: &Report, result: &Result<(), RunFault>) -> bool {
    let refused = matches!(result, Err(RunFault::Failed(text)) if ToolFault::is_read_only_refusal(text));
    !refused && !report.faults.iter().any(|fault| fault.reason == STORE_NOT_READY)
}
