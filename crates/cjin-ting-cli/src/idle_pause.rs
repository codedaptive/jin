use std::time::{Duration, Instant};

pub(crate) const IDLE_FLOOR: Duration = Duration::from_secs(5);

pub(crate) fn idle_pause(asked: Option<Instant>, work_seen: bool, now: Instant, until: Option<Instant>) -> Option<Instant> {
    let floor = asked? + IDLE_FLOOR;
    let end = until.unwrap_or(floor);
    (!work_seen && now < floor && now < end).then_some(end)
}
