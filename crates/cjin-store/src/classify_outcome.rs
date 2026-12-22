use crate::StoredOutcome;

pub fn classify_outcome<F, I, E>(outcome: String, output: F) -> Result<StoredOutcome, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    if cjin_rows::skip(&outcome, || {
        output().map(|texts| texts.into_iter().filter(|text| !crate::is_cut::is_cut(text.as_ref())))
    })? {
        Ok(StoredOutcome::Skip)
    } else {
        Ok(StoredOutcome::Result(outcome))
    }
}

#[cfg(test)]
#[path = "classify_outcome_tests.rs"]
mod tests;
