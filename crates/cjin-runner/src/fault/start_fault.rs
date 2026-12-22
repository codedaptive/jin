use crate::tool_fault_lines;
use procio::ProcError;

pub fn start_fault(cmd: &procio::Cmd, io: std::io::Error) -> String {
    let tool = cmd.program.to_string_lossy();
    let mut text = tool.to_string();
    for arg in &cmd.args {
        text.push(' ');
        text.push_str(&arg.to_string_lossy());
    }
    let cause = match procio::spawn_error_of(cmd, io) {
        ProcError::NotFound { .. } => return tool_fault_lines(&tool, &text, "not installed", "tool-missing"),
        ProcError::Spawn { io, .. } => io.to_string(),
        error @ ProcError::TimedOut { .. } => error.to_string(),
    };
    tool_fault_lines(&tool, &text, &cause, "tool-failed")
}
