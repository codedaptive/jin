pub fn ended_by_stop(message: &str) -> bool {
    message.contains(crate::told_to_stop::TOLD)
}
