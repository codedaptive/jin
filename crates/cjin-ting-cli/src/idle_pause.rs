use crate::idle_clock::IdleClock;
use std::time::{Duration, Instant};

const IDLE_FLOOR: Duration = Duration::from_secs(5);

pub(crate) fn idle_pause(clock: IdleClock, now: Instant, until: Option<Instant>) -> Option<Instant> {
    let floor = clock.asked? + IDLE_FLOOR;
    let end = until.unwrap_or(floor);
    (!clock.work_seen && now < floor && now < end).then_some(end)
}
