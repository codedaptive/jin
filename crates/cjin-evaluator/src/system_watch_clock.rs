use cjin_rows::WatchClock;
use std::time::Instant;

pub struct SystemWatchClock;

impl WatchClock for SystemWatchClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}
