use std::time::{Duration, Instant};

pub(crate) fn call_elapsed() -> Duration {
    crate::STARTED.get_or_init(Instant::now).elapsed()
}
