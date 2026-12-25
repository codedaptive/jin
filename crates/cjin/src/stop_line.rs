use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) const TOLD_LINE: &str = "cjin was told to stop: ";

pub(crate) fn stop_line(said: &AtomicBool, ended: usize) -> Option<String> {
    if said.swap(true, Ordering::Relaxed) {
        return None;
    }
    let runs = if ended == 1 { "run" } else { "runs" };
    Some(format!("{TOLD_LINE}it ended {ended} {runs} and launched nothing more."))
}
