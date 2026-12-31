use std::time::{Duration, Instant};

const TING_WAIT: Duration = Duration::from_secs(300);

pub(crate) fn ting_wait_end_at(anchor: Option<Instant>, now: Instant) -> Instant {
    anchor.unwrap_or(now) + TING_WAIT
}

#[cfg(test)]
#[path = "ting_wait_end_at_tests.rs"]
mod tests;
