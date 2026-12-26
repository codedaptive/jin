use crate::{command_line, Ended, MetFault};
use std::time::{Duration, Instant};

pub fn spawn_failed(
    cmd: &procio::Cmd, io: std::io::Error, deadline: Option<Instant>, limit: Duration,
) -> Result<Ended, String> {
    let seen = Instant::now();
    let error = procio::spawn_error_of(cmd, io);
    if deadline.is_none_or(|deadline| seen < deadline) {
        return Err(crate::fault::start_fault_of(cmd, error));
    }
    let (cause, reason) = crate::fault::start_cause(error);
    Ok(Ended {
        status: None, stdout: String::new(), stderr: String::new(), limit, bounded: true, cut: true, held: false,
        stop: None,
        fault: Some(MetFault::new(&cmd.program.to_string_lossy(), &command_line(cmd), &cause, reason, seen)),
    })
}

#[cfg(test)]
#[path = "spawn_failed_tests.rs"]
mod tests;
