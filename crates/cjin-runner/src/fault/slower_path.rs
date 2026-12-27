pub(crate) fn slower_path(tool: &str, command: &str, reason: &str) -> String {
    match reason {
        "internal" => cjin_cases::ToolFault::internal().slower_path,
        "tool-missing" => format!("{tool} installed, then the same command"),
        _ => format!("{command} run by hand until it answers, then the same command"),
    }
}
