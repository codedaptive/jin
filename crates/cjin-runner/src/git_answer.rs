use crate::{git_fault::git_fault, StepFault, StopKind, WaitEnd};
use std::process::ExitStatus;
use std::time::{Duration, Instant};

pub(crate) fn git_answer(
    args: &[&str], met: Instant, end: Result<WaitEnd, String>, limit: Duration, by_bound: bool, kind: StopKind,
) -> Result<ExitStatus, StepFault> {
    let what = format!("git {}", crate::git_args::git_args(args));
    match end {
        Ok(WaitEnd::Exited(status)) => Ok(status),
        Ok(WaitEnd::Stopped) => Err(crate::stopped_fault(kind, &what).into()),
        Ok(WaitEnd::Deadline) if by_bound => Err(crate::stopped_fault(StopKind::Bound, &what).into()),
        Ok(WaitEnd::Deadline) => Err(StepFault::Tool(git_fault(
            args, met, &format!("no answer within {} s; it was stopped with every process it started", limit.as_secs()),
        ))),
        Err(error) => Err(StepFault::Tool(git_fault(args, met, &error))),
    }
}

#[cfg(test)]
#[path = "git_answer_tests.rs"]
mod tests;
