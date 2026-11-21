use std::time::SystemTime;

use super::millis_since_epoch::millis_since_epoch;

/// Milliseconds since the Unix epoch, now.
pub fn now_ms() -> u64 {
    millis_since_epoch(SystemTime::now())
}
