use crate::stop_requests::FIRST_STOP_NS;
use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn stop_grace_left() -> Option<Duration> {
    if !crate::stop_requested() {
        return None;
    }
    let first = Duration::from_nanos(FIRST_STOP_NS.load(SeqCst));
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    Some(Duration::from_secs(2).saturating_sub(now.saturating_sub(first)))
}
