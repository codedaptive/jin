use cjin_rows::whole_second;
use std::time::{Duration, SystemTime};

pub(crate) fn settle_wait(changed: SystemTime, now: SystemTime) -> Option<Duration> {
    if !whole_second(changed) {
        return None;
    }
    let Some(until) = changed.checked_add(cjin_rows::change_margin(changed)) else { return Some(Duration::MAX) };
    until.duration_since(now).ok().map(|wait| wait + Duration::from_nanos(1))
}

#[cfg(test)]
#[path = "settle_wait_tests.rs"]
mod tests;
