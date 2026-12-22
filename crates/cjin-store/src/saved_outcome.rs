use crate::{classify_outcome, StoredOutcome, SKIPPED};
use std::convert::Infallible;

pub fn saved_outcome<'a>(outcome: &'a str, output: &str) -> &'a str {
    let Ok(stored) = classify_outcome(outcome.into(), || Ok::<_, Infallible>([output]));
    if stored == StoredOutcome::Skip { SKIPPED } else { outcome }
}

#[cfg(test)]
#[path = "saved_outcome_tests.rs"]
mod tests;
