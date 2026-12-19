use crate::SKIPPED;

pub fn failing(outcome: &str) -> bool {
    !matches!(outcome, "pass" | SKIPPED)
}

#[cfg(test)]
#[path = "failing_tests.rs"]
mod tests;
