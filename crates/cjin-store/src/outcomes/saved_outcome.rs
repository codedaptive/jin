use crate::SKIPPED;
use std::convert::Infallible;

pub fn saved_outcome<'a>(kind: Option<&str>, outcome: &'a str, name: &str, output: &str) -> &'a str {
    let Ok(skipped) = cjin_rows::skip(kind, outcome, name, || Ok::<_, Infallible>([output]));
    if skipped { SKIPPED } else { outcome }
}

#[cfg(test)]
#[path = "saved_outcome_tests.rs"]
mod tests;
