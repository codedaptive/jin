use crate::stop_line::stop_line;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn exit_stop_line(said: &AtomicBool, failed: &AtomicBool, ended: u64) -> Option<String> {
    stop_line(said, usize::try_from(ended).unwrap_or(usize::MAX), !failed.load(Ordering::Relaxed))
}
