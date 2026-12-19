use crate::stop_requests::STOP_REQUESTS;
use std::sync::atomic::Ordering::SeqCst;

pub fn request_stop() {
    let _ = STOP_REQUESTS.try_update(SeqCst, SeqCst, |count| count.checked_add(1));
}
