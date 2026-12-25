use std::time::{Duration, Instant};

pub(crate) const TING_WAIT: Duration = Duration::from_secs(300);

pub(crate) fn ting_until(now: Instant, elapsed: Duration) -> Instant {
    now.checked_sub(elapsed).unwrap_or(now) + TING_WAIT
}

#[cfg(test)]
#[path = "ting_until_tests.rs"]
mod tests;
