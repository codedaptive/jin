use crate::save_failed::save_failed;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn save_kept(error: &str, earlier: Option<&str>, failed: &AtomicBool) -> bool {
    let kept = !save_failed(error) && !earlier.is_some_and(save_failed);
    if !kept {
        failed.store(true, Ordering::Relaxed);
    }
    kept
}
