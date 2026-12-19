pub(crate) fn fault_reason(message: &str) -> Option<String> {
    let line = message.lines().next_back()?;
    let (reason, path) = line.strip_prefix("tool fault: ")?.split_once("; slower path: ")?;
    if reason.is_empty() || reason.contains(char::is_whitespace) || path.trim().is_empty() {
        return None;
    }
    Some(reason.to_owned())
}
