use crate::{command_line, Judge, MetFault, WaitEnd};
use std::time::Instant;

pub fn judged_wait(
    judge: Judge, deadline: Option<Instant>, cmd: &procio::Cmd, wait: impl FnOnce() -> Result<WaitEnd, String>,
) -> Result<(WaitEnd, bool, Option<MetFault>, Instant), MetFault> {
    let end = wait();
    let seen = Instant::now();
    let fault = |cause: &str| {
        MetFault::new(&cmd.program.to_string_lossy(), &command_line(cmd), cause, "tool-failed", seen)
    };
    let end = match end {
        Ok(end) if judge == Judge::Answer => end,
        other => {
            let (end, cut) = crate::wait_bounded::wait_bounded(other, deadline, seen).map_err(|e| fault(&e))?;
            return Ok((end, cut, None, seen));
        }
    };
    let late = deadline.is_some_and(|deadline| seen >= deadline);
    let met = match &end {
        WaitEnd::Exited(status) if late && !status.success() => Some(fault(&crate::exit_cause::exit_cause(status))),
        _ => None,
    };
    Ok((end, false, met, seen))
}

#[cfg(test)]
#[path = "judged_wait_tests.rs"]
mod tests;
