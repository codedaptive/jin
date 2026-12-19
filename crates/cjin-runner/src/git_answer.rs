use crate::{git_fault::git_fault, WaitEnd};
use std::process::ExitStatus;
use std::time::Duration;

pub(crate) fn git_answer(
    args: &[&str], end: Result<WaitEnd, String>, limit: Duration, by_bound: bool, stopped: bool,
) -> Result<ExitStatus, String> {
    let what = format!("git {}", crate::git_args::git_args(args));
    let end = if stopped { Ok(WaitEnd::Stopped) } else { end };
    match end {
        Ok(WaitEnd::Exited(status)) => Ok(status),
        Ok(WaitEnd::Stopped) => Err(crate::told_to_stop(&what)),
        Ok(WaitEnd::Deadline) if by_bound => Err(format!(
            "{what} was stopped at the bound --within gave this invocation, with every process it started. Give a \
             larger --within, or none."
        )),
        Ok(WaitEnd::Deadline) => Err(git_fault(
            args, &format!("no answer within {} s; it was stopped with every process it started", limit.as_secs()),
        )),
        Err(error) => Err(git_fault(args, &error)),
    }
}

#[cfg(test)]
#[path = "git_answer_tests.rs"]
mod tests;
