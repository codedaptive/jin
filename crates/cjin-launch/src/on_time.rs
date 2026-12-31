use cjin_runner::StopKind;
use std::time::Instant;

pub(crate) fn on_time(
    met: Instant, stop: StopKind, bound: Option<Instant>, stop_at: Option<Instant>,
) -> bool {
    let instant = match stop {
        StopKind::Bound => bound,
        StopKind::Ended | StopKind::Refused => stop_at,
        StopKind::PassedOver => return true,
    };
    instant.is_some_and(|at| met < at)
}

#[cfg(test)]
#[path = "on_time_tests.rs"]
mod tests;
