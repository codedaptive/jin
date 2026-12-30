use super::WatchWork;
use std::time::Instant;

impl WatchWork {
    pub fn at_bound(&mut self) {
        self.cut = cjin_runner::deadline().filter(|end| *end <= Instant::now());
    }
}
