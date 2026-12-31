use std::time::{Duration, Instant};

pub(crate) fn time_left(deadline: Option<Instant>, now: Instant) -> Option<Duration> {
    deadline.map(|end| end.saturating_duration_since(now))
}
