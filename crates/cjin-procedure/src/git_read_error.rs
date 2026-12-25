pub(crate) fn git_read_error(code: &str, error: String) -> String {
    if cjin_runner::passes_through(&error) && !error.starts_with("1:") {
        return error;
    }
    format!("{code}:{error}")
}
