use crate::{held_spawn, Ended, MetFault, Pipes};
use std::process::Stdio;

pub fn run_judged(cmd: &procio::Cmd, judge: crate::Judge) -> Result<Ended, MetFault> {
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late(limit, bounded, crate::launch_refused()) {
        return Ok(ended);
    }
    let spawned = held_spawn(procio::command_for(cmd, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()));
    let (mut child, family) = match spawned {
        Ok(spawned) => spawned,
        Err(e) => return crate::spawn_failed::spawn_failed(cmd, e, crate::deadline(), limit),
    };
    let pipes = Pipes::take(&mut child);
    crate::finish_owned::finish_owned(cmd, judge, child, family, pipes, limit, bounded)
}
