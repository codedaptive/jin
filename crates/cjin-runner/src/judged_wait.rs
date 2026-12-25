use crate::{Judge, WaitEnd};
use std::time::Instant;

pub fn judged_wait(
    judge: Judge, deadline: Option<Instant>, wait: impl FnOnce() -> Result<WaitEnd, String>,
) -> Result<(WaitEnd, bool), String> {
    crate::wait_bounded::wait_bounded(wait, judge.bound(deadline))
}
