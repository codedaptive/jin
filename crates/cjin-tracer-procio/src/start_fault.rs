use cjin_tracer::StartFault;
use procio::Outcome;
use std::time::Instant;

pub(super) fn start_fault(outcome: &Outcome, met: Instant) -> Option<StartFault> {
    let (reason, cause) = match outcome {
        Outcome::NotInstalled => ("tool-missing", "not installed"),
        Outcome::CouldNotStart { reason } => ("tool-failed", reason.as_str()),
        _ => return None,
    };
    Some(StartFault { reason: reason.into(), cause: cause.into(), met })
}
