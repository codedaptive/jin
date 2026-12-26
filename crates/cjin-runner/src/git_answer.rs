use crate::{git_fault::git_fault, RunFault, StopKind, WaitEnd};
use std::process::ExitStatus;
use std::time::Duration;

pub(crate) fn git_answer(
    args: &[&str], end: Result<WaitEnd, String>, limit: Duration, by_bound: bool, stopped: bool, kind: StopKind,
) -> Result<ExitStatus, RunFault> {
    let what = format!("git {}", crate::git_args::git_args(args));
    let end = if stopped { Ok(WaitEnd::Stopped) } else { end };
    match end {
        Ok(WaitEnd::Exited(status)) => Ok(status),
        Ok(WaitEnd::Stopped) => Err(crate::stopped_fault(kind, &what)),
        Ok(WaitEnd::Deadline) if by_bound => Err(crate::stopped_fault(StopKind::Bound, &what)),
        Ok(WaitEnd::Deadline) => Err(RunFault::Failed(git_fault(
            args, &format!("no answer within {} s; it was stopped with every process it started", limit.as_secs()),
        ))),
        Err(error) => Err(RunFault::Failed(git_fault(args, &error))),
    }
}

#[cfg(test)]
#[path = "git_answer_tests.rs"]
mod tests;
