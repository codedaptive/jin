use super::workspace_fault::workspace_fault;
use cjin_runner::{RunFault, StepFault};
use std::path::Path;

pub(super) fn workspace_run_fault(top: &Path, tracked: bool, fault: StepFault, seen: std::time::Instant) -> StepFault {
    match fault {
        StepFault::Run(RunFault::Failed(message)) => workspace_fault(top, tracked, &message, seen).unwrap_or_else(|| message.into()),
        stop => stop,
    }
}
