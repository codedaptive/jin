use crate::StoredOutcome;

pub fn classify_outcome(outcome: String) -> StoredOutcome {
    if outcome == crate::SKIPPED {
        StoredOutcome::Skip
    } else {
        StoredOutcome::Result(outcome)
    }
}

#[cfg(test)]
#[path = "classify_outcome_tests.rs"]
mod tests;
