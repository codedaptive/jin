use crate::SKIPPED;
use std::convert::Infallible;

pub fn decided_outcome<'a>(outcome: &'a str, whole_output: &str) -> &'a str {
    if outcome != "error" {
        return outcome;
    }
    let Ok(skipped) = cjin_rows::skip(outcome, || Ok::<_, Infallible>([whole_output]));
    if skipped { SKIPPED } else { outcome }
}

#[cfg(test)]
#[path = "decided_outcome_tests.rs"]
mod tests;
