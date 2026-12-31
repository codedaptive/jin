use crate::{classify_outcome, StoredOutcome, SKIPPED};
use std::convert::Infallible;

pub fn read_outcome(kind: Option<&str>, outcome: String, name: &str, output: &str) -> String {
    let Ok(result) = classify_outcome(kind, outcome, name, || Ok::<_, Infallible>([output]));
    match result {
        StoredOutcome::Skip => SKIPPED.to_string(),
        StoredOutcome::Result(outcome) | StoredOutcome::Damaged(outcome) => outcome,
    }
}

#[cfg(test)]
#[path = "read_outcome_tests.rs"]
mod tests;
