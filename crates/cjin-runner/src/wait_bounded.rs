use crate::WaitEnd;
use std::time::Instant;

pub(crate) fn wait_bounded(
    wait: impl FnOnce() -> Result<WaitEnd, String>, bound: Option<Instant>,
) -> Result<(WaitEnd, bool), String> {
    let end = wait();
    let seen = Instant::now();
    match end {
        Err(e) => crate::wait_error_at::wait_error_at(e, bound, crate::stop_requested_at(), seen),
        Ok(WaitEnd::Exited(_)) if crate::past_bound(seen, bound) => Ok((WaitEnd::Deadline, true)),
        Ok(end) => Ok((end, false)),
    }
}

#[cfg(test)]
#[path = "wait_bounded_tests.rs"]
mod tests;
