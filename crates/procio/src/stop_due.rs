use crate::stop_clock::now_ns;
use crate::stop_requests::{FIRST_STOP_NS, STOP_REQUESTS};
use crate::STOP_GRACE;
use std::sync::atomic::Ordering::SeqCst;

pub fn stop_due() -> bool {
    let requests = STOP_REQUESTS.load(SeqCst);
    let first = FIRST_STOP_NS.load(SeqCst);
    let now = if requests == 1 && first != 0 { now_ns() } else { 0 };
    stop_due_at(requests, first, now)
}

pub(crate) fn stop_due_at(requests: u8, first_ns: u64, now_ns: u64) -> bool {
    match requests {
        0 => false,
        1 => u128::from(now_ns.saturating_sub(first_ns)) >= STOP_GRACE.as_nanos(),
        _ => true,
    }
}
