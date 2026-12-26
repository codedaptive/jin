pub fn run_listing(
    cmd: &procio::Cmd, reason: &str, faults: &crate::BoundFaults, key: &str,
) -> Result<String, crate::RunFault> {
    let mut ended = crate::run_bounded(cmd)?;
    faults.keep(key, &mut ended);
    ended.build_output(&crate::command_line(cmd), reason)
}
