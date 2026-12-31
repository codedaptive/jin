pub fn skip<F, I, E>(kind: Option<&str>, outcome: &str, test: &str, output: F) -> Result<bool, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    crate::skip_forms::skip_forms(kind, outcome, test, output)
}

#[cfg(test)]
#[path = "skip_tests.rs"]
mod tests;
