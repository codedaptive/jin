use crate::{held_spawn, Ended, Pipes};
use std::process::Stdio;

pub fn run_bounded_merged(cmd: &procio::Cmd) -> Result<Ended, String> {
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late(limit, bounded, crate::launch_refused()) {
        return Ok(ended);
    }
    let program = cmd.program.to_string_lossy();
    let (reader, writer) = std::io::pipe().map_err(|e| format!("{program}: {e}"))?;
    let error = writer.try_clone().map_err(|e| format!("{program}: {e}"))?;
    let spawned = held_spawn(procio::command_for(cmd, None, &[], false)
        .stdin(Stdio::null()).stdout(writer).stderr(error));
    let (mut child, mut family) = match spawned {
        Ok(spawned) => spawned,
        Err(e) => return crate::spawn_failed::spawn_failed(cmd, e, crate::deadline(), limit),
    };
    #[cfg(unix)]
    let id = {
        use std::os::fd::AsRawFd;
        procio::pipe_id(reader.as_raw_fd())
    };
    #[cfg(not(unix))]
    let id = None;
    let pipes = Pipes::merged(reader, id);
    let (end, cut) = crate::wait_bounded::wait_bounded(
        || family.wait_tied(&mut child, Some(std::time::Instant::now() + limit), crate::stop_tie::stop_tie(bounded)),
        crate::deadline(),
    )?;
    Ok(Ended::from_drained(&program, end, pipes.drain(), limit, bounded || cut, cut, None))
}
