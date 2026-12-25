pub fn run_listing(cmd: &procio::Cmd, reason: &str) -> Result<String, String> {
    crate::run_bounded(cmd)?.listing_output(&crate::command_line::command_line(cmd), reason)
}
