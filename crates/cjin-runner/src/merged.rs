use crate::{own_group, wait_watched, Ended, Pipes, Waited};
use std::process::{Command, Stdio};

pub fn run_bounded_merged(command: &mut Command) -> Result<Ended, String> {
    if let Some(ended) = Ended::too_late() {
        return Ok(ended);
    }
    let program = command.get_program().to_string_lossy().into_owned();
    let (limit, bounded) = crate::build_limit();
    let (reader, writer) = std::io::pipe().map_err(|e| format!("{program}: {e}"))?;
    let error = writer.try_clone().map_err(|e| format!("{program}: {e}"))?;
    let started = own_group(command).stdin(Stdio::null()).stdout(writer).stderr(error).spawn();
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = started.map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::merged(reader);
    let waited = wait_watched(&mut child, limit, None)?;
    let status = match waited {
        Waited::Exited(status) => Some(status),
        Waited::Limit | Waited::Quiet | Waited::Told => None,
    };
    Ok(Ended::from_drained(&program, status, pipes.drain(), limit, bounded, waited == Waited::Told))
}
