use std::sync::OnceLock;
use std::time::Duration;

static LIMITS: OnceLock<(Duration, Duration)> = OnceLock::new();

pub fn set_limits(test: Duration, build: Duration) {
    let _ = LIMITS.set((test, build));
}

pub(crate) fn in_force() -> (Duration, Duration) {
    LIMITS.get().copied().unwrap_or((Duration::from_secs(30), Duration::from_secs(6 * 60)))
}
