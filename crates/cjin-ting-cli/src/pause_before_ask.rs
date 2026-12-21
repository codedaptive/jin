use crate::PAUSE;
use std::time::Instant;

pub(crate) fn pause_before_ask(end: Instant) -> bool {
    let left = end.saturating_duration_since(Instant::now());
    if left.is_zero() || cjin_runner::stop_requested() {
        return false;
    }
    std::thread::sleep(PAUSE.min(left));
    Instant::now() < end && !cjin_runner::stop_requested()
}
