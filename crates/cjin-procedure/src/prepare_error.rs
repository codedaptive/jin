use crate::add_met_faults::add_met_faults;
use cjin_report::Report;
use cjin_runner::{RunError, RunFault};

pub(crate) fn prepare_error(error: RunError, report: &mut Report) -> RunFault {
    match error {
        RunError::Bounded { message, stop, fault, .. } | RunError::NeverStarted { message, stop, fault } => {
            add_met_faults(report, fault, cjin_discovery::work_stopped_at(true));
            RunFault::Stopped(stop, message)
        }
        RunError::Unfinished { message, fault, .. } => {
            add_met_faults(report, fault, cjin_discovery::work_stopped_at(true));
            RunFault::Failed(message)
        }
        RunError::Fatal(message)
        | RunError::LeftOut(message)
        | RunError::Unknown { message, .. }
        | RunError::Gone { message }
        | RunError::FileNotFound { message, .. }
        | RunError::Pending { message, .. } => RunFault::Failed(message),
        RunError::Learned(_) | RunError::Partial(_) => RunFault::Failed(cjin_cases::ToolFault::internal().line()),
    }
}
