pub fn same_build(recorded: Option<&str>, running: &str) -> bool {
    let unread = running.strip_suffix(')').and_then(|rest| rest.rsplit_once(" (")).is_some_and(|(_, id)| id == crate::jin_build::UNREAD);
    !unread && recorded == Some(running)
}

#[cfg(test)]
#[path = "same_build_tests.rs"]
mod tests;
