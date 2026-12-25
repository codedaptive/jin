use crate::SKIPPED;

pub(crate) fn known_outcome(outcome: &str) -> bool {
    matches!(outcome, "pass" | "fail" | "error" | SKIPPED)
}

#[cfg(test)]
#[path = "known_outcome_tests.rs"]
mod tests;
