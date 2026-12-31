use std::time::{Duration, Instant};

pub(crate) fn stop_requested_at_from(now: Instant, now_ns: u64, first_ns: u64) -> Option<Instant> {
    if first_ns == 0 {
        return None;
    }
    Some(now.checked_sub(Duration::from_nanos(now_ns.saturating_sub(first_ns))).unwrap_or(now))
}
