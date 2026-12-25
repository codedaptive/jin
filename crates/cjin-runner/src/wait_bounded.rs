use crate::WaitEnd;
use std::time::Instant;

pub(crate) fn wait_bounded(
    wait: impl FnOnce() -> Result<WaitEnd, String>, bound: Option<Instant>,
) -> Result<(WaitEnd, bool), String> {
    let end = wait()?;
    let seen = Instant::now();
    match end {
        WaitEnd::Exited(_) if crate::past_bound(seen, bound) => Ok((WaitEnd::Deadline, true)),
        end => Ok((end, false)),
    }
}
