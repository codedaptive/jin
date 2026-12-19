pub(super) fn tool_fault(error: String) -> String {
    if error.starts_with("4:") || cjin_runner::at_bound(&error) || cjin_runner::ended_by_stop(&error) {
        error
    } else {
        format!("4:{error}")
    }
}
