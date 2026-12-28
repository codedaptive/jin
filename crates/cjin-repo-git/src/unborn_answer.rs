use cjin_runner::{RunFault, StopKind};

pub(crate) fn unborn_answer(what: &str, stop: Option<StopKind>, code: Option<i32>, stderr: &[u8]) -> Result<bool, RunFault> {
    if let Some(kind) = stop {
        return Err(cjin_runner::stopped_fault(kind, what));
    }
    match code {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(RunFault::Failed(format!("{what}: {}", String::from_utf8_lossy(stderr).trim()))),
    }
}
