use crate::wait_deadline::wait_deadline;
use std::time::Duration;

pub fn drain_pipes(mut done: impl FnMut() -> bool, grace: Duration) -> bool {
    matches!(wait_deadline(|| Ok(done().then_some(())), grace), Ok(Some(())))
}
