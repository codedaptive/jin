use crate::internal_path::INTERNAL_PATH;
use crate::tool_fault::tool_fault;
use cjin_cases::ToolFault;

pub(crate) fn config_fault(error: String) -> String {
    if error.starts_with("4:") && ToolFault::from_text(&error).is_some() {
        return error;
    }
    if error.contains(": [limits] ") {
        return tool_fault("bad-config", "that line fixed, then the same command", &error);
    }
    tool_fault("internal", INTERNAL_PATH, &error)
}
