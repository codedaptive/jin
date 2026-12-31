use crate::instant_clock::instant_ns;
use crate::stop_requested_at_from::stop_requested_at_from;
use crate::stop_requests::STOP_REQUESTED_AT_NS;
use std::sync::atomic::Ordering::SeqCst;
use std::time::Instant;

pub fn stop_requested_at() -> Option<Instant> {
    let first = STOP_REQUESTED_AT_NS.load(SeqCst);
    let raw = instant_ns();
    let now = Instant::now();
    stop_requested_at_from(now, raw, first)
}
