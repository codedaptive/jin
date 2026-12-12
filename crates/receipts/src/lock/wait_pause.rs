use std::time::Duration;

pub(crate) fn wait_pause(interval: Duration) -> Duration {
    interval.clamp(Duration::from_millis(1), Duration::from_millis(50))
}
