use crate::add_met_faults::add_met_faults;
use cjin_report::Report;
use cjin_runner::RunError;

pub(crate) fn prepare_error(error: RunError, report: &mut Report) -> String {
    match error {
        RunError::Bounded { message, fault, .. } => {
            add_met_faults(report, fault, crate::work_stopped_at::work_stopped_at(true));
            message
        }
        RunError::Fatal(message)
        | RunError::LeftOut(message)
        | RunError::Unknown { message, .. }
        | RunError::Gone { message }
        | RunError::FileNotFound { message, .. }
        | RunError::Pending { message, .. } => message,
        RunError::Learned(_) | RunError::Partial(_) => cjin_cases::ToolFault::internal().line(),
    }
}
