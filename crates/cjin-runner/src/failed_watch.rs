use crate::{failed_look::failed_look, first_reached::first_reached, Waited};
use procio::StopCause;
use std::time::Instant;

pub(crate) fn failed_watch(
    end: Instant, deadline: Option<Instant>, stop_at: Option<Instant>, error: String, seen: Instant,
) -> Result<Waited, String> {
    let (reached, requested) = first_reached(Some(end), deadline, stop_at, seen);
    Ok(match failed_look(reached, requested, error, seen)? {
        StopCause::OverLimit => Waited::Limit,
        StopCause::Bound => Waited::Bound,
        _ => Waited::Told,
    })
}

#[cfg(test)]
#[path = "failed_watch_tests.rs"]
mod tests;
