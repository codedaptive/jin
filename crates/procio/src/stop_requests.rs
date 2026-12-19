use std::sync::atomic::{AtomicU64, AtomicU8};

#[cfg(unix)]
use std::time::Duration;

pub(crate) static STOP_REQUESTS: AtomicU8 = AtomicU8::new(0);
pub(crate) static FIRST_STOP_NS: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
pub(crate) fn remaining_grace(limit: Duration) -> Duration {
    if crate::kill_requested() {
        return Duration::ZERO;
    }
    crate::stop_grace_left().unwrap_or(limit).min(limit)
}
