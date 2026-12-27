use crate::add_met_faults::add_met_faults;
use cjin_report::Report;
use cjin_runner::{Ending, RunError, RunFault};

pub(crate) fn prepare_error(error: RunError, report: &mut Report) -> RunFault {
    let RunError { ending, faults, .. } = error;
    match ending {
        Ending::Bounded { message, stop } | Ending::NeverStarted { message, stop } => {
            add_met_faults(report, faults.into_iter().next(), cjin_discovery::work_stopped_at(true));
            RunFault::Stopped(stop, message)
        }
        Ending::Unfinished { message } => {
            add_met_faults(report, faults.into_iter().next(), cjin_discovery::work_stopped_at(true));
            RunFault::Failed(message)
        }
        Ending::Fatal(message) => {
            add_met_faults(report, faults.into_iter().next(), cjin_discovery::work_stopped_at(true));
            RunFault::Failed(message)
        }
        Ending::LeftOut(message)
        | Ending::Unknown { message, .. }
        | Ending::Gone { message }
        | Ending::FileNotFound { message, .. }
        | Ending::Pending { message, .. } => RunFault::Failed(message),
        Ending::Learned(_) | Ending::Partial => RunFault::Failed(cjin_cases::ToolFault::internal().line()),
    }
}
