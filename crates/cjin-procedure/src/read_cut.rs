use std::time::{Duration, Instant};

pub(crate) fn read_cut(what: &str, now: Instant, within: Option<Instant>) -> Result<(), String> {
    match within {
        Some(end) if now >= end => Err(cjin_runner::stopped_text(what, Duration::ZERO, true, "")),
        _ => Ok(()),
    }
}
