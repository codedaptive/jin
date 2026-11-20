//! `group_kill_cmd`: SIGKILL for a run's process group, the last step of a tree stop.

use std::num::NonZeroU32;
use std::time::Duration;

use crate::Cmd;

/// `kill` gets no input and ends at once; the limit is there because Temperare's `run` waits forever without one,
/// and 10 s is far longer than it needs.
const KILL_TIMEOUT: Duration = Duration::from_secs(10);

/// `kill -KILL -- -<pgid>`. A minus sign in front of the id tells `kill` to address a group; the bare `--` before
/// it ends the flags, so `-<pgid>` is taken as a target. It catches a process that the stop by pid missed but that
/// still belongs to the run's group.
pub(crate) fn group_kill_cmd(pgid: NonZeroU32) -> Cmd {
    Cmd {
        args: vec!["-KILL".into(), "--".into(), format!("-{pgid}").into()],
        timeout: Some(KILL_TIMEOUT),
        ..Cmd::new("kill")
    }
}
