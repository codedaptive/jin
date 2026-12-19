pub(crate) fn git_read_error(code: &str, error: String) -> String {
    if error.starts_with("1:") || error.starts_with("4:") || cjin_runner::ended_by_stop(&error) {
        return error;
    }
    format!("{code}:{error}")
}
