use crate::stop_requests::STOP_REQUESTS;
use std::sync::atomic::Ordering::SeqCst;

pub fn kill_requested() -> bool {
    STOP_REQUESTS.load(SeqCst) >= 2
}
