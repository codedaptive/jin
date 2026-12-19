pub fn ended_by_stop(message: &str) -> bool {
    !message.starts_with("1:") && message.contains(crate::told_to_stop::TOLD)
}
