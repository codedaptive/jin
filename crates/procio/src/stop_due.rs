use crate::stop_clock::now_ns;
use crate::stop_requests::{FIRST_STOP_NS, STOP_REQUESTS};
use crate::stop_due_at::stop_due_at;
use std::sync::atomic::Ordering::SeqCst;

pub fn stop_due() -> bool {
    let requests = STOP_REQUESTS.load(SeqCst);
    let first = FIRST_STOP_NS.load(SeqCst);
    let now = if requests == 1 && first != 0 { now_ns() } else { 0 };
    stop_due_at(requests, first, now)
}
