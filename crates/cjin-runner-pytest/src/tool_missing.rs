pub(crate) fn tool_missing(not_installed: bool, output: &str, program: &str) -> Option<String> {
    let tool = if not_installed {
        program
    } else if output.lines().any(|line| line == "CJIN_TOOL_MISSING pytest") {
        "pytest"
    } else {
        return None;
    };
    Some(cjin_cases::ToolFault::new("tool-missing", format!("{tool} installed, then the same command"))
        .error(&format!("{tool} is not installed")))
}
