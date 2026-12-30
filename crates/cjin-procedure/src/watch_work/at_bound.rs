use super::WatchWork;
use std::time::Instant;

impl WatchWork {
    pub fn at_bound(&mut self) {
        self.cut = reached_bound(cjin_runner::deadline(), Instant::now());
    }
}

fn reached_bound(deadline: Option<Instant>, now: Instant) -> Option<Instant> {
    deadline.filter(|end| *end <= now)
}

#[cfg(test)]
#[path = "at_bound_tests.rs"]
mod tests;
