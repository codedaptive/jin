use crate::stop_requests::{FIRST_STOP_NS, STOP_REQUESTS};
use std::sync::atomic::Ordering::SeqCst;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn request_stop() {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let _ = FIRST_STOP_NS.compare_exchange(0, u64::try_from(now.as_nanos()).unwrap_or_default(), SeqCst, SeqCst);
    let _ = STOP_REQUESTS.try_update(SeqCst, SeqCst, |count| count.checked_add(1));
}
