use crate::{too_late::too_late, own_group, wait_watched, Ended, Pipes, Waited};
use std::process::{Command, Stdio};

pub fn run_bounded_merged(command: &mut Command) -> Result<Ended, String> {
    if let Some(ended) = too_late() {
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
    let (status, stopped) = match wait_watched(&mut child, limit, None)? {
        Waited::Exited(status) => (Some(status), false),
        Waited::Stopped => (None, true),
        Waited::Quiet | Waited::Limit => (None, false),
    };
    let (stdout, _) = pipes.finish();
    Ok(Ended {
        status, stopped, limit, bounded,
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::new(),
    })
}
