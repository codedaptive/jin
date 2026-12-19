use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn told_to_stop(said: &AtomicBool, ended: usize) -> Option<String> {
    if said.swap(true, Ordering::Relaxed) {
        return None;
    }
    let runs = if ended == 1 { "run" } else { "runs" };
    Some(format!("cjin was told to stop: it ended {ended} {runs} and launched nothing more; what finished is saved."))
}
