use std::time::{SystemTime, UNIX_EPOCH};

/// A time as milliseconds since the Unix epoch. A clock set before 1970 reads 0; one past `u64::MAX` milliseconds
/// reads `u64::MAX`.
pub(super) fn millis_since_epoch(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |since| u64::try_from(since.as_millis()).unwrap_or(u64::MAX))
}
