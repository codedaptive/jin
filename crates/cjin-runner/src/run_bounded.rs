use crate::{held_spawn, Ended, Pipes};
use std::process::{Command, Stdio};

pub fn run_bounded(command: &mut Command) -> Result<Ended, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late(limit, bounded) {
        return Ok(ended);
    }
    let (mut child, mut family) = held_spawn(command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()))
        .map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::take(&mut child);
    let end = crate::wait_stoppable(&mut child, &mut family, Some(std::time::Instant::now() + limit))?;
    Ok(Ended::from_drained(&program, end, pipes.drain(), limit, bounded))
}
