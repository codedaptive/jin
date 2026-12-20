use std::time::{Duration, Instant};

pub(super) struct BuildDeadline {
    end: Instant,
    limit: Duration,
    bounded: bool,
}

impl BuildDeadline {
    pub(super) fn new(start: Instant, (limit, bounded): (Duration, bool)) -> Self {
        Self { end: start + limit, limit, bounded }
    }

    pub(super) fn left(&self, now: Instant) -> (Duration, bool) {
        (self.end.saturating_duration_since(now), self.bounded)
    }

    pub(super) fn stopped_text(&self, reason: &str) -> String {
        cjin_runner::stopped_text("the Cargo build", self.limit, self.bounded, reason)
    }
}

#[cfg(test)]
#[path = "build_deadline_tests.rs"]
mod tests;
