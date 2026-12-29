use std::thread;
use std::time::{Duration, Instant};

use crate::stop_cause::StopCause;

const SLICE: Duration = Duration::from_millis(50);

impl StopCause {
    pub(crate) fn nap(tick: Duration, until: Option<Instant>, wake: fn() -> bool) {
        let left = until.map_or(Duration::MAX, |until| until.saturating_duration_since(Instant::now()));
        let total = tick.min(left);
        let started = Instant::now();
        while !wake() && started.elapsed() < total {
            thread::sleep(total.saturating_sub(started.elapsed()).min(SLICE));
        }
    }
}
