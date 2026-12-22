use crate::{Ended, Pipes};
use std::process::Stdio;

pub fn run_bounded_merged(cmd: &procio::Cmd) -> Result<Ended, String> {
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late(limit, bounded) {
        return Ok(ended);
    }
    let program = cmd.program.to_string_lossy();
    let (reader, writer) = std::io::pipe().map_err(|e| format!("{program}: {e}"))?;
    let error = writer.try_clone().map_err(|e| format!("{program}: {e}"))?;
    let mut child = procio::command_for(cmd, None, &[], cfg!(unix))
        .stdin(Stdio::null()).stdout(writer).stderr(error).spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::merged(reader);
    let end = crate::wait_stoppable(&mut child, Some(std::time::Instant::now() + limit))?;
    Ok(Ended::from_drained(&program, end, pipes.drain(), limit, bounded))
}
