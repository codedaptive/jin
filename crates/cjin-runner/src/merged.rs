use crate::{held_spawn, Ended, MetFault, Pipes};
use std::process::Stdio;

pub fn run_bounded_merged(cmd: &procio::Cmd) -> Result<Ended, MetFault> {
    let (limit, bounded) = crate::build_limit();
    if let Some(ended) = Ended::too_late(limit, bounded, crate::launch_refused()) {
        return Ok(ended);
    }
    let program = cmd.program.to_string_lossy();
    let pipe_fault = |e: std::io::Error| {
        let seen = std::time::Instant::now();
        MetFault::new(&program, &crate::command_line(cmd), &e.to_string(), "tool-failed", seen)
    };
    let (reader, writer) = std::io::pipe().map_err(pipe_fault)?;
    let error = writer.try_clone().map_err(pipe_fault)?;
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
    let judged = crate::judged_wait(
        crate::Judge::Build, crate::deadline(), cmd,
        || family.wait_tied(&mut child, Some(std::time::Instant::now() + limit), crate::stop_tie::stop_tie(bounded)),
    )?;
    Ok(Ended::from_drained(&program, judged, pipes.drain(), limit, bounded))
}
