use crate::tool_fault::tool_fault;

pub(crate) fn config_fault(error: String) -> String {
    if cjin_cases::ToolFault::from_text(&error).is_some_and(|fault| fault.reason == "old-config") {
        return error;
    }
    tool_fault("bad-config", "that line fixed, then the same command", error.trim_start_matches("4:"))
}
