use crate::runs_ended::RUNS_ENDED;
use std::sync::atomic::Ordering::SeqCst;

pub fn note_run_end() {
    if crate::stop_requested() {
        RUNS_ENDED.fetch_add(1, SeqCst);
    }
}
