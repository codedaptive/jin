use crate::{command_line, Ended, MetFault};
use std::time::{Duration, Instant};

pub fn spawn_failed(
    cmd: &procio::Cmd, io: std::io::Error, deadline: Option<Instant>, limit: Duration,
) -> Result<Ended, MetFault> {
    let seen = Instant::now();
    let error = procio::spawn_error_of(cmd, io);
    let (cause, reason) = crate::fault::start_cause(error);
    let fault = MetFault::new(&cmd.program.to_string_lossy(), &command_line(cmd), &cause, reason, seen);
    if deadline.is_none_or(|deadline| seen < deadline) {
        return Err(fault);
    }
    Ok(Ended {
        status: None, stdout: String::new(), stderr: String::new(), limit, bounded: true, cut: true, held: false,
        stop: None, fault: Some(fault), seen, limit_met: None,
    })
}

#[cfg(test)]
#[path = "spawn_failed_tests.rs"]
mod tests;
