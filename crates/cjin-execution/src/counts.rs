use super::stat::Stat;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SUBSECOND_MARGIN: Duration = Duration::from_millis(100);
const WHOLE_SECOND_MARGIN: Duration = Duration::from_secs(2);

pub(super) fn counts(stat: Stat, started: SystemTime) -> bool {
    match stat {
        Stat::Gone | Stat::Unreadable | Stat::Untimed => true,
        Stat::At(changed) => changed >= started.checked_sub(margin(changed)).unwrap_or(UNIX_EPOCH),
    }
}

fn margin(changed: SystemTime) -> Duration {
    match changed.duration_since(UNIX_EPOCH) {
        Ok(since) if since.subsec_nanos() != 0 => SUBSECOND_MARGIN,
        _ => WHOLE_SECOND_MARGIN,
    }
}

#[cfg(test)]
#[path = "counts_tests.rs"]
mod tests;
