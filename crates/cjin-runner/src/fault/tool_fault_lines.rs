pub fn tool_fault_lines(tool: &str, command: &str, cause: &str, reason: &str) -> String {
    let slower = super::slower_path(tool, command, reason);
    format!("4:{tool}: {command}: {cause}\ntool fault: {reason}; slower path: {slower}")
}
