use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn stop_line(said: &AtomicBool, ended: usize) -> Option<String> {
    if said.swap(true, Ordering::Relaxed) {
        return None;
    }
    Some(cjin_report::told_stop_line(ended))
}
