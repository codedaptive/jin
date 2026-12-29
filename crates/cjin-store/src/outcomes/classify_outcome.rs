use crate::StoredOutcome;

pub fn classify_outcome<F, I, E>(kind: Option<&str>, outcome: String, name: &str, output: F) -> Result<StoredOutcome, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    if cjin_rows::earlier_skip(kind, &outcome, name, output)? {
        Ok(StoredOutcome::Skip)
    } else {
        Ok(StoredOutcome::Result(outcome))
    }
}

#[cfg(test)]
#[path = "classify_outcome_tests.rs"]
mod tests;
