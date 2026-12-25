use crate::{held_spawn, Ended, Pipes};
use std::process::Stdio;

pub fn run_judged(cmd: &procio::Cmd, judge: crate::Judge) -> Result<crate::Ended, String> {
    let program = cmd.program.to_string_lossy();
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late(limit, bounded, crate::stop_requested()) {
        return Ok(ended);
    }
    let (mut child, mut family) = held_spawn(procio::command_for(cmd, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()))
        .map_err(|e| crate::start_fault(cmd, e))?;
    let pipes = Pipes::take(&mut child);
    let (end, cut) = crate::judged_wait(
        judge, crate::deadline(), || family.wait(&mut child, Some(std::time::Instant::now() + limit)))?;
    Ok(Ended::from_drained(&program, end, pipes.drain(), limit, bounded || cut, cut))
}
