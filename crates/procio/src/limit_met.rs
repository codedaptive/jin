use std::time::{Duration, Instant};

use crate::outcome::Outcome;

pub(crate) fn limit_met(outcome: &Outcome, start: Instant, end: Instant, limit: Option<Duration>) -> (Duration, Option<Instant>) {
    let met = match outcome {
        Outcome::OverLimit => limit.map(|limit| start + limit),
        _ => None,
    };
    (end.duration_since(start), met)
}

#[cfg(test)]
#[path = "limit_met_tests.rs"]
mod tests;
