use crate::{command_line, Judge, MetFault, WaitEnd};
use std::time::Instant;

pub fn judged_wait(
    judge: Judge, deadline: Option<Instant>, cmd: &procio::Cmd, wait: impl FnOnce() -> Result<WaitEnd, String>,
) -> Result<(WaitEnd, bool, Option<MetFault>), String> {
    if judge == Judge::Build {
        return crate::wait_bounded::wait_bounded(wait, deadline).map(|(end, cut)| (end, cut, None));
    }
    let end = wait();
    let seen = Instant::now();
    let late = deadline.is_some_and(|deadline| seen >= deadline);
    let fault = |cause: &str| {
        Some(MetFault::new(&cmd.program.to_string_lossy(), &command_line(cmd), cause, "tool-failed", seen))
    };
    match end {
        Err(e) => crate::wait_error_at::wait_error_at(e, deadline, crate::stop_requested_at(), seen).map(|(end, cut)| (end, cut, None)),
        Ok(WaitEnd::Exited(status)) if late && !status.success() => {
            Ok((WaitEnd::Exited(status), false, fault(&crate::exit_cause::exit_cause(&status))))
        }
        Ok(end) => Ok((end, false, None)),
    }
}

#[cfg(test)]
#[path = "judged_wait_tests.rs"]
mod tests;
