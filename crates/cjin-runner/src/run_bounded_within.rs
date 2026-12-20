use crate::{own_group, Ended, Pipes};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub fn run_bounded_within(command: &mut Command, limit: Duration, bounded: bool) -> Result<Ended, String> {
    if let Some(ended) = Ended::too_late(limit, true) {
        return Ok(Ended { bounded, ..ended });
    }
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = own_group(command).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let pipes = Pipes::take(&mut child);
    let end = crate::wait_stoppable(&mut child, Some(Instant::now() + limit))?;
    Ok(Ended::from_drained(&program, end, pipes.drain(), limit, bounded))
}
