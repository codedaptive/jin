use crate::{held_spawn, Ended, Pipes};
use std::process::Stdio;

pub fn run_judged(cmd: &procio::Cmd, judge: crate::Judge) -> Result<crate::Ended, String> {
    let program = cmd.program.to_string_lossy();
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late(limit, bounded, crate::launch_refused()) {
        return Ok(ended);
    }
    let spawned = held_spawn(procio::command_for(cmd, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()));
    let (mut child, mut family) = match spawned {
        Ok(spawned) => spawned,
        Err(e) => return crate::spawn_failed::spawn_failed(cmd, e, crate::deadline(), limit),
    };
    let pipes = Pipes::take(&mut child);
    let (end, cut, fault) = crate::judged_wait(
        judge, crate::deadline(), cmd,
        || family.wait_tied(&mut child, Some(std::time::Instant::now() + limit), crate::stop_tie::stop_tie(bounded)),
    )?;
    Ok(Ended::from_drained(&program, end, pipes.drain(), limit, bounded || cut, cut, fault))
}
