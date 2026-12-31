use crate::stop_clock::now_ns;
use crate::stop_requests::{FIRST_STOP_NS, STOP_REQUESTS};
use std::sync::atomic::Ordering::SeqCst;

pub fn request_stop() {
    if let Ok(0) = STOP_REQUESTS.try_update(SeqCst, SeqCst, |count| count.checked_add(1)) {
        let _ = FIRST_STOP_NS.compare_exchange(0, now_ns().max(1), SeqCst, SeqCst);
    }
}
