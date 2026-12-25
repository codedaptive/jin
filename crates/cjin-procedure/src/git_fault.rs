use cjin_cases::ToolFault;

pub fn git_fault(error: String) -> String {
    if cjin_runner::ended_by_stop(&error) || cjin_runner::at_bound(&error) || ToolFault::from_text(&error).is_some() {
        return error;
    }
    let cause = error.split_once("; tool fault: git; ").map_or(error.as_str(), |(cause, _)| cause);
    ToolFault::new("git", "the same command once git answers").error(cause.strip_prefix("4:").unwrap_or(cause))
}
