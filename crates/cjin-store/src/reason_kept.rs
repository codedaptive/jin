use crate::{saved_outcome, SKIPPED};
use cjin_rows::Reason;

pub fn reason_kept<'a>(outcome: &str, output: &str, reason: Option<&'a Reason>) -> Option<&'a Reason> {
    if saved_outcome(outcome, output) == SKIPPED { None } else { reason }
}

#[cfg(test)]
#[path = "reason_kept_tests.rs"]
mod tests;
