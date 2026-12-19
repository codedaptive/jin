pub(super) fn tool_fault(error: String) -> String {
    if error.starts_with("4:") { error } else { format!("4:{error}") }
}
