use crate::time::utc::utc;
use std::time::{SystemTime, UNIX_EPOCH};

const SEVEN_DAYS_SECONDS: u64 = 604_800;

pub fn build_times(now: SystemTime) -> (String, String) {
    let seconds = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    (utc(seconds), utc(seconds.saturating_sub(SEVEN_DAYS_SECONDS)))
}

#[cfg(test)]
#[path = "build_times_tests.rs"]
mod tests;
