use crate::{saved_outcome, SavedRun, SKIPPED};

pub fn saved_reason<'a>(run: &'a SavedRun) -> Option<&'a cjin_rows::Reason> {
    if saved_outcome(run.outcome, run.output) == SKIPPED { None } else { run.reason.as_ref() }
}

#[cfg(test)]
#[path = "saved_reason_tests.rs"]
mod tests;
