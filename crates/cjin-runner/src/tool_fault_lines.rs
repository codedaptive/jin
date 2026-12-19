pub fn tool_fault_lines(tool: &str, command: &str, cause: &str, reason: &str) -> String {
    let slower = if reason == "tool-missing" {
        format!("{tool} installed, then the same command")
    } else {
        format!("{command} run by hand until it answers, then the same command")
    };
    format!("4:{tool}: {command}: {cause}\ntool fault: {reason}; slower path: {slower}")
}
