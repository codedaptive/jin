use receipts::{Outcome, Verdict};

pub(super) fn outcome(verdict: Verdict, reason: &str, exit_code: i32) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code: Some(exit_code) }
}
