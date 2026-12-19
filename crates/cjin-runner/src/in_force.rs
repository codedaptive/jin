use crate::set_limits::LIMITS;
use std::time::Duration;

pub(crate) fn in_force() -> (Duration, Duration) {
    LIMITS.get().copied().unwrap_or((Duration::from_secs(30), Duration::from_secs(6 * 60)))
}

#[cfg(test)]
#[path = "in_force_tests.rs"]
mod tests;
