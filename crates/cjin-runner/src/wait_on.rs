use crate::waitable::Waitable;
use crate::WaitEnd;
use std::time::{Duration, Instant};

pub(crate) fn wait_on(
    child: &mut impl Waitable,
    until: Option<Instant>,
    stopped: impl Fn() -> bool,
) -> Result<WaitEnd, String> {
    let mut next_look = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(WaitEnd::Exited(status)),
            Err(error) => {
                child.stop_tree();
                return Err(error.to_string());
            }
            Ok(None) => {}
        }
        if stopped() {
            child.stop_tree();
            return Ok(WaitEnd::Stopped);
        }
        if until.is_some_and(|end| Instant::now() >= end) {
            child.stop_tree();
            return Ok(WaitEnd::Deadline);
        }
        if Instant::now() >= next_look {
            child.look();
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
#[path = "wait_on_tests.rs"]
mod tests;
