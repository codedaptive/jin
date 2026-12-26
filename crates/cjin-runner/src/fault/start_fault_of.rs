use procio::ProcError;

pub(crate) fn start_fault_of(cmd: &procio::Cmd, error: ProcError) -> String {
    let (cause, reason) = super::start_cause(error);
    crate::tool_fault_lines(&cmd.program.to_string_lossy(), &crate::command_line(cmd), &cause, reason)
}
