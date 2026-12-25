use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) const STOP_LINE_START: &str = "cjin was told to stop: it ended ";

pub(crate) fn stop_line(said: &AtomicBool, ended: usize, kept: bool) -> Option<String> {
    if said.swap(true, Ordering::Relaxed) {
        return None;
    }
    let runs = if ended == 1 { "run" } else { "runs" };
    let outcome = if kept { "saved" } else { "not kept" };
    Some(format!("{STOP_LINE_START}{ended} {runs} and launched nothing more; what finished is {outcome}."))
}
