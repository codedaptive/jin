pub fn skip<F, I, E>(outcome: &str, test: &str, output: F) -> Result<bool, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    crate::earlier_skip(outcome, test, output)
}

#[cfg(test)]
#[path = "skip_tests.rs"]
mod tests;
