pub fn run_build(cmd: &procio::Cmd, reason: &str) -> Result<String, String> {
    crate::run_bounded(cmd).map_err(crate::tool_fault)?.build_output(&crate::command_line::command_line(cmd), reason)
}
