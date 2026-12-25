use cjin_report::ENDING_STARTS;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) const TOLD_BODY: &str = "it ended ";

pub(crate) fn stop_line(said: &AtomicBool, ended: usize) -> Option<String> {
    if said.swap(true, Ordering::Relaxed) {
        return None;
    }
    let runs = if ended == 1 { "run" } else { "runs" };
    Some(format!("{}{TOLD_BODY}{ended} {runs} and launched nothing more.", ENDING_STARTS[0]))
}
