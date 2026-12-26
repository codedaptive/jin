use cjin_runner::{RunFault, StopKind};

pub(crate) fn git_failure(what: &str, stop: Option<StopKind>, run: &cjin_runner::GitRun) -> Option<RunFault> {
    if let Some(kind) = stop {
        return Some(cjin_runner::stopped_fault(kind, what));
    }
    if !run.status.success() {
        return Some(RunFault::Failed(format!("{what}: {}", String::from_utf8_lossy(&run.stderr).trim())));
    }
    None
}
