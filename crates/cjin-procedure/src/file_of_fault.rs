use cjin_cases::ToolFault;

pub(crate) fn file_of_fault(error: String) -> String {
    if cjin_runner::ended_by_stop(&error) || cjin_runner::at_bound(&error) || ToolFault::from_text(&error).is_some() {
        return error;
    }
    ToolFault::internal().error(error.strip_prefix("4:").or_else(|| error.strip_prefix("3:")).unwrap_or(&error))
}

#[cfg(test)]
#[path = "file_of_fault_tests.rs"]
mod tests;
