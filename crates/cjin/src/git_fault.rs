use crate::tool_fault::tool_fault;

pub(crate) fn git_fault(error: String) -> String {
    if cjin_runner::ended_by_stop(&error) || (cjin_runner::at_bound(&error) && !error.starts_with("4:")) {
        return error;
    }
    let cause = error.strip_prefix("4:").unwrap_or(&error);
    tool_fault("git", "the same command once git answers", cause)
}
