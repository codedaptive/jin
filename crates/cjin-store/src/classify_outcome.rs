use crate::StoredOutcome;

pub fn classify_outcome<F, I, E>(outcome: String, _output: F) -> Result<StoredOutcome, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    if outcome == crate::SKIPPED {
        Ok(StoredOutcome::Skip)
    } else {
        Ok(StoredOutcome::Result(outcome))
    }
}

#[cfg(test)]
#[path = "classify_outcome_tests.rs"]
mod tests;
