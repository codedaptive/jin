use crate::WaitEnd;
use std::time::Instant;

pub(crate) fn wait_error_at(
    error: String, bound: Option<Instant>, stop_at: Option<Instant>, seen: Instant,
) -> Result<(WaitEnd, bool), String> {
    let (reached, requested) = crate::first_reached::first_reached(None, bound, stop_at, seen);
    match crate::failed_look::failed_look(reached, requested, error, seen)? {
        procio::StopCause::Told => Ok((WaitEnd::Stopped, false)),
        _ => Ok((WaitEnd::Deadline, true)),
    }
}

#[cfg(test)]
#[path = "wait_error_at_tests.rs"]
mod tests;
