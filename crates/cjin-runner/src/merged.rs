use crate::{held_spawn, wait_bounded, Ended, Pipes};
use std::process::{Command, Stdio};

pub fn run_bounded_merged(command: &mut Command) -> Result<Ended, String> {
    if let Some(ended) = Ended::too_late() {
        return Ok(ended);
    }
    let program = command.get_program().to_string_lossy().into_owned();
    let (limit, bounded) = crate::build_limit();
    let (reader, writer) = std::io::pipe().map_err(|e| format!("{program}: {e}"))?;
    let error = writer.try_clone().map_err(|e| format!("{program}: {e}"))?;
    let started = held_spawn(command.stdin(Stdio::null()).stdout(writer).stderr(error));
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let (mut child, mut family) = started.map_err(|e| crate::start_fault(command, e))?;
    #[cfg(unix)]
    let id = {
        use std::os::fd::AsRawFd;
        procio::pipe_id(reader.as_raw_fd())
    };
    #[cfg(not(unix))]
    let id = None;
    let pipes = Pipes::merged(reader, id);
    let status = wait_bounded(&mut child, &mut family, limit)?;
    Ok(Ended::from_drained(&program, status, pipes.drain(), limit, bounded))
}
