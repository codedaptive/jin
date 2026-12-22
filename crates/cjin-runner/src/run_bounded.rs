use crate::{Ended, Pipes};
use std::process::Stdio;

pub fn run_bounded(cmd: &procio::Cmd) -> Result<Ended, String> {
    let program = cmd.program.to_string_lossy();
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late(limit, bounded) {
        return Ok(ended);
    }
    let mut child = procio::command_for(cmd, None, &[], cfg!(unix))
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::take(&mut child);
    let end = crate::wait_stoppable(&mut child, Some(std::time::Instant::now() + limit))?;
    Ok(Ended::from_drained(&program, end, pipes.drain(), limit, bounded))
}
