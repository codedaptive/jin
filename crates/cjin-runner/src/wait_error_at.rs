use crate::WaitEnd;
use std::time::Instant;

pub(crate) fn wait_error_at(error: String, bound: Option<Instant>, seen: Instant) -> Result<(WaitEnd, bool), String> {
    match procio::failed_wait(
        bound.is_some_and(|end| seen >= end).then_some(procio::StopCause::Bound), false, error, seen,
    ) {
        procio::Outcome::CouldNotFinish { reason, .. } => Err(reason),
        _ => Ok((WaitEnd::Deadline, true)),
    }
}

#[cfg(test)]
#[path = "wait_error_at_tests.rs"]
mod tests;
