use std::time::{Duration, Instant};

pub(crate) fn build_end(now: Instant, build: Duration, within: Option<Instant>) -> Instant {
    let end = now + build;
    within.map_or(end, |bound| end.min(bound))
}

#[cfg(test)]
#[path = "build_end_tests.rs"]
mod tests;
