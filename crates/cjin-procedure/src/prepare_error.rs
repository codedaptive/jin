use crate::add_met_faults::add_met_faults;
use cjin_report::Report;
use cjin_runner::{Ending, RunError, RunFault, UnknownMessage};

pub(crate) fn prepare_error(error: RunError, report: &mut Report, launched: bool) -> RunFault {
    let RunError { ending, faults, .. } = error;
    match ending {
        Ending::Bounded { message, stop } | Ending::NeverStarted { message, stop } => {
            add_met_faults(report, faults.into_iter().next(), cjin_discovery::work_stopped_at(true), launched);
            RunFault::Stopped(stop, message)
        }
        Ending::Unfinished { message } | Ending::Fatal(message) => {
            add_met_faults(report, faults.into_iter().next(), cjin_discovery::work_stopped_at(true), launched);
            RunFault::Failed(message)
        }
        Ending::Unknown { message, .. } => {
            let header = UnknownMessage::header(&message);
            let output = UnknownMessage::output(&message).trim_end_matches('\n');
            report.findings.push(if output.is_empty() {
                header.to_owned()
            } else {
                format!("{header}\n{}", cjin_cases::bound_message(output))
            });
            RunFault::Failed(header.to_owned())
        }
        Ending::LeftOut(message)
        | Ending::Gone { message }
        | Ending::FileNotFound { message, .. }
        | Ending::Pending { message, .. } => RunFault::Failed(message),
        Ending::NotStarted { .. } | Ending::Learned(_) | Ending::Partial => {
            RunFault::Failed(cjin_cases::ToolFault::internal().line())
        }
    }
}
