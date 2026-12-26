pub(crate) fn slower_path(tool: &str, command: &str, reason: &str) -> String {
    if reason == "tool-missing" {
        format!("{tool} installed, then the same command")
    } else {
        format!("{command} run by hand until it answers, then the same command")
    }
}
