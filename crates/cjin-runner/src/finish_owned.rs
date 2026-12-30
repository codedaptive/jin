use crate::{Ended, Family, Judge, MetFault, Pipes, WaitEnd};
use std::process::Child;
use std::time::{Duration, Instant};

pub(crate) fn finish_owned(
    cmd: &procio::Cmd, judge: Judge, mut child: Child, mut family: Family, pipes: Pipes, limit: Duration,
    bounded: bool,
) -> Result<Ended, MetFault> {
    let mut exited = false;
    let limit_at = Instant::now() + limit;
    let judged = crate::judged_wait(judge, crate::deadline(), cmd, || {
        let tie = crate::stop_tie::stop_tie(bounded);
        let end = family.wait_tied(&mut child, Some(limit_at), tie, false);
        exited = matches!(end, Ok(WaitEnd::Exited(_)));
        end
    })?;
    let drained = pipes.drain();
    if exited {
        family.end(child.id());
    }
    Ok(Ended::from_drained(&cmd.program.to_string_lossy(), judged, drained, limit, bounded, limit_at))
}
