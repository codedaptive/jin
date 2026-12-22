use crate::internal_path::INTERNAL_PATH;
use crate::tool_fault::tool_fault;

pub(crate) fn config_fault(error: String) -> String {
    if error.starts_with("4:") && cjin_cases::ToolFault::from_text(&error).is_some() {
        return error;
    }
    if error.contains(": [limits] ") {
        return tool_fault("bad-config", "that line fixed, then the same command", &error);
    }
    tool_fault("internal", INTERNAL_PATH, error.strip_prefix("4:").unwrap_or(&error))
}
