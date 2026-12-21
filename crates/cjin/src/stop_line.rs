use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn stop_line(said: &AtomicBool, ended: usize, kept: bool) -> Option<String> {
    if said.swap(true, Ordering::Relaxed) {
        return None;
    }
    let runs = if ended == 1 { "run" } else { "runs" };
    let finished = if kept { "saved" } else { "not kept" };
    Some(format!("cjin was told to stop: it ended {ended} {runs} and launched nothing more; what finished is {finished}."))
}
