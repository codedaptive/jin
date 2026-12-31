pub fn earlier_skip<F, I, E>(kind: Option<&str>, outcome: &str, test: &str, output: F) -> Result<bool, E>
where
    F: FnOnce() -> Result<I, E>,
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    crate::skip_forms::skip_forms(kind, outcome, test, || {
        output().map(|texts| texts.into_iter().filter(|text| crate::cut_count(text.as_ref()).is_none()))
    })
}

#[cfg(test)]
#[path = "earlier_skip_tests.rs"]
mod tests;
