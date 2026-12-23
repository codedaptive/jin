pub(crate) fn run_why(why_error: &str) -> Option<String> {
    let error = why_error.trim();
    (!error.is_empty()).then(|| crate::bound_message(error))
}
