use crate::internal_path::INTERNAL_PATH;
use crate::tool_fault::tool_fault;

pub(crate) fn config_fault(error: String) -> String {
    if error.lines().next_back().is_some_and(|line| line.starts_with("tool fault:")) {
        error
    } else {
        tool_fault("internal", INTERNAL_PATH, &error)
    }
}
