use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) fn run_end_ms(ended_at: SystemTime) -> i64 {
    ended_at
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX))
}

#[cfg(test)]
#[path = "run_end_ms_tests.rs"]
mod tests;
