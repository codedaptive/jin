use crate::{command_line, MetFault, WaitEnd};
use std::time::Instant;

pub(crate) fn wait_bounded(
    wait: impl FnOnce() -> Result<WaitEnd, String>, bound: Option<Instant>, cmd: &procio::Cmd,
) -> Result<(WaitEnd, bool, Option<MetFault>), String> {
    let end = wait();
    let seen = Instant::now();
    match end {
        Err(e) if bound.is_some_and(|end| seen >= end) => {
            let fault = MetFault::new(&cmd.program.to_string_lossy(), &command_line(cmd), &e, "tool-failed", seen);
            Ok((WaitEnd::Deadline, true, Some(fault)))
        }
        Err(e) => Err(e),
        Ok(WaitEnd::Exited(_)) if crate::past_bound(seen, bound) => Ok((WaitEnd::Deadline, true, None)),
        Ok(end) => Ok((end, false, None)),
    }
}

#[cfg(test)]
#[path = "wait_bounded_tests.rs"]
mod tests;
