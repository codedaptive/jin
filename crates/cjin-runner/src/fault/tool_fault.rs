pub fn tool_fault(error: String) -> String {
    if super::passes_through::passes_through(&error) {
        error
    } else {
        format!("4:{error}")
    }
}
