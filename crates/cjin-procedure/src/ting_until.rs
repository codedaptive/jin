use std::time::{Duration, Instant};

const TING_WAIT: Duration = Duration::from_secs(300);

pub(crate) fn ting_until(now: Instant, elapsed: Duration, within: Option<Instant>) -> Instant {
    let start = now.checked_sub(elapsed).unwrap_or(now);
    let end = start + TING_WAIT;
    within.map_or(end, |bound| bound.min(end))
}

#[cfg(test)]
#[path = "ting_until_tests.rs"]
mod tests;
