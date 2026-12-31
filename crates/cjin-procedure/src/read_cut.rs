use cjin_runner::{RunFault, StopKind};
use std::time::{Duration, Instant};

pub(crate) fn read_cut(what: &str, now: Instant, within: Option<Instant>) -> Result<(), RunFault> {
    match within {
        Some(end) if now >= end => Err(RunFault::Stopped(StopKind::Bound, cjin_runner::stopped_text(what, Duration::ZERO, true, ""))),
        _ => Ok(()),
    }
}
