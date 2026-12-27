use std::time::Instant;

pub fn note_stop_end(seen: Option<Instant>, code: Option<i32>, signal: Option<i32>) -> bool {
    let ended = crate::ended_after_stop(seen, crate::stop_requested_at());
    if ended && (code.is_some() || signal.is_some()) {
        crate::note_run_end();
    }
    ended
}
