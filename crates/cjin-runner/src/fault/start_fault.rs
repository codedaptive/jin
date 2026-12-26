pub fn start_fault(cmd: &procio::Cmd, io: std::io::Error) -> String {
    super::start_fault_of(cmd, procio::spawn_error_of(cmd, io))
}
