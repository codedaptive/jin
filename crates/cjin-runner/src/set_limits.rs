use std::sync::OnceLock;
use std::time::Duration;

pub(crate) static LIMITS: OnceLock<(Duration, Duration)> = OnceLock::new();

pub fn set_limits(test: Duration, build: Duration) {
    let _ = LIMITS.set((test, build));
}
