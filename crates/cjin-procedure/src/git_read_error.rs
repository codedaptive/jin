pub(crate) fn git_read_error(code: &str, error: String) -> String {
    if cjin_runner::ended_by_stop(&error) || cjin_runner::at_bound(&error) {
        return error;
    }
    format!("{code}:{error}")
}
