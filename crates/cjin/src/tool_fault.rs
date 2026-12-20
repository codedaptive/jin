pub(crate) fn tool_fault(reason: &str, slower_path: &str, cause: &str) -> String {
    cjin_cases::ToolFault::new(reason, slower_path).error(cause)
}
