pub(crate) fn listing_cause(cause: String) -> String {
    if cause.starts_with("1:") {
        return cause;
    }
    if cjin_cases::ToolFault::from_text(&cause).is_some() {
        format!("4:{cause}")
    } else {
        cjin_cases::ToolFault::internal().error(&cause)
    }
}
