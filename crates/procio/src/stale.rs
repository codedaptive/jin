use crate::process_start::process_start;
use crate::start::Start;

const CLOCK_SLACK_NANOS: u128 = 2_000_000_000;

pub fn stale(pid: u32, started_by: u128) -> bool {
    ended_or_reused(process_start(pid), started_by)
}

pub(super) fn ended_or_reused(start: Start, started_by: u128) -> bool {
    match start {
        Start::Gone => true,
        Start::At(started) => started > started_by.saturating_add(CLOCK_SLACK_NANOS),
        Start::Unknown => false,
    }
}
