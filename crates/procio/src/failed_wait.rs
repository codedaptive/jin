use std::time::Instant;

use crate::outcome::Outcome;
use crate::stop_cause::StopCause;

pub fn failed_wait(stopped: Option<StopCause>, requested: bool, reason: String, met: Instant) -> Outcome {
    match stopped {
        Some(StopCause::Told) => Outcome::Told,
        Some(StopCause::Hung) => Outcome::Hung,
        Some(StopCause::OverLimit) => Outcome::OverLimit,
        Some(StopCause::Bound) => Outcome::Told,
        None if requested => Outcome::Told,
        None => Outcome::CouldNotFinish { reason, met },
    }
}

#[cfg(test)]
#[path = "failed_wait_tests.rs"]
mod tests;
