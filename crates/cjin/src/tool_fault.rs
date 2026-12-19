pub(crate) fn tool_fault(reason: &str, slower_path: &str, cause: &str) -> String {
    format!("4:{cause}\ntool fault: {reason}; slower path: {slower_path}")
}
