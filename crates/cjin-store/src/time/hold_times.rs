use crate::time::utc::utc;
use std::time::{SystemTime, UNIX_EPOCH};

const HOLD_SECONDS: u64 = 3_600;

pub fn hold_times(now: SystemTime) -> (String, String) {
    let seconds = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    (utc(seconds), utc(seconds.saturating_sub(HOLD_SECONDS)))
}

#[cfg(test)]
#[path = "hold_times_tests.rs"]
mod tests;
