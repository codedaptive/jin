use crate::tool_fault_lines;
use procio::ProcError;
use std::process::Command;

pub(crate) fn start_fault(command: &Command, io: std::io::Error) -> String {
    let tool = command.get_program().to_string_lossy();
    let mut text = tool.to_string();
    for arg in command.get_args() {
        text.push(' ');
        text.push_str(&arg.to_string_lossy());
    }
    let cause = match procio::spawn_error_of(command, io) {
        ProcError::NotFound { .. } => return tool_fault_lines(&tool, &text, "not installed", "tool-missing"),
        ProcError::Spawn { io, .. } => io.to_string(),
        error @ ProcError::TimedOut { .. } => error.to_string(),
    };
    tool_fault_lines(&tool, &text, &cause, "tool-failed")
}
