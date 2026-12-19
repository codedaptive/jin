pub(crate) fn git_read_error(code: &str, error: String) -> String {
    if cjin_runner::ended_by_stop(&error) {
        return error;
    }
    if cjin_runner::stop_requested() {
        return cjin_runner::told_to_stop("a git read");
    }
    format!("{code}:{error}")
}
