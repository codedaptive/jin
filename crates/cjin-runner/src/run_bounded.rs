use crate::too_late::too_late;
use crate::{own_group, wait_watched, Ended, Pipes, Waited};
use std::process::{Command, Stdio};

pub fn run_bounded(command: &mut Command) -> Result<Ended, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = too_late() {
        return Ok(ended);
    }
    let mut child = own_group(command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::take(&mut child);
    let (status, stopped) = match wait_watched(&mut child, limit, None)? {
        Waited::Exited(status) => (Some(status), false),
        Waited::Stopped => (None, true),
        Waited::Quiet | Waited::Limit => (None, false),
    };
    Ok(Ended::from_drained(&program, status, stopped, pipes.drain(), limit, bounded))
}
