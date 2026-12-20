use crate::StoredOutcome;

pub fn stored_outcome_of<F, I, E>(outcome: &str, output: F) -> Result<StoredOutcome, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    Ok(if cjin_rows::skip(outcome, output)? {
        StoredOutcome::Skip
    } else {
        StoredOutcome::Result(outcome.to_string())
    })
}

#[cfg(test)]
#[path = "stored_outcome_of_tests.rs"]
mod tests;
