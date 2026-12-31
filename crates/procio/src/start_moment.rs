use std::time::Instant;

use crate::outcome::Outcome;

pub(crate) fn start_moment(outcome: &Outcome, seen: &mut Option<Instant>) -> Option<Instant> {
    match outcome {
        Outcome::CouldNotStart { .. } | Outcome::NotInstalled => seen.take().or_else(|| Some(Instant::now())),
        _ => None,
    }
}

#[cfg(test)]
#[path = "start_moment_tests.rs"]
mod tests;
