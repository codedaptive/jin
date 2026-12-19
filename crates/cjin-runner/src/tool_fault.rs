pub fn tool_fault(error: String) -> String {
    if crate::shaped_fault(&error) {
        error
    } else {
        format!("4:{error}")
    }
}
