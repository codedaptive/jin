pub(crate) fn fault_tag(error: String) -> String {
    if error.starts_with("1:")
        || error.starts_with("4:")
        || error.contains("was stopped at the bound --within gave this invocation")
        || cjin_runner::ended_by_stop(&error)
    {
        return error;
    }
    format!("4:{error}")
}
