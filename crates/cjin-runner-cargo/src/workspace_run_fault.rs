use super::workspace_fault::workspace_fault;
use cjin_runner::RunFault;
use std::path::Path;

pub(super) fn workspace_run_fault(top: &Path, tracked: bool, fault: RunFault) -> RunFault {
    match fault {
        RunFault::Failed(message) => RunFault::Failed(workspace_fault(top, tracked, &message).unwrap_or(message)),
        stop => stop,
    }
}
