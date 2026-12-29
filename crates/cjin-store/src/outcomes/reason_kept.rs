use crate::{saved_outcome, SKIPPED};
use cjin_rows::Reason;

pub fn reason_kept<'a>(
    kind: Option<&str>, outcome: &str, name: &str, output: &str, reason: Option<&'a Reason>,
) -> Option<&'a Reason> {
    if saved_outcome(kind, outcome, name, output) == SKIPPED { None } else { reason }
}

#[cfg(test)]
#[path = "reason_kept_tests.rs"]
mod tests;
