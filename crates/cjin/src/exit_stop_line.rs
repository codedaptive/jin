use crate::stop_line::stop_line;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn exit_stop_line(said: &AtomicBool, failed: &AtomicBool) -> Option<String> {
    stop_line(said, 0, !failed.load(Ordering::Relaxed))
}
