//! `kill_group`: on a timeout, kill every process in the child's group, with a bounded wait for the kill itself.
//!
//! No sibling unit tests: it spawns `kill`, a real process, which a unit test may not. It is proved by the
//! integration test `timeout_kills_a_grandchild_holding_stdout` in `tests/run.rs`.

use std::num::NonZeroU32;
use std::process::{Child, Stdio};

use crate::command_for::command_for;
use crate::kill_group_cmd::kill_group_cmd;
use crate::kill_timeout::KILL_TIMEOUT;
use crate::wait_deadline::wait_deadline;

/// Kills every process in the child's group: the child started one of its own because the timeout is set. The
/// kill is spawned here, in the caller's group, not through `run`: its `Cmd` has a timeout, so `run` would give it
/// a group of its own and, were it stuck, stop it with another timed kill, and so on. Here a stuck kill is killed
/// alone, with no second stop. The wait for it is bounded by `KILL_TIMEOUT`. Every result is dropped.
pub(crate) fn kill_group(child: &Child) {
    let Some(pgid) = NonZeroU32::new(child.id()) else { return };
    let kill = kill_group_cmd(pgid);
    if let Ok(mut k) =
        command_for(&kill, None, &[], false).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
    {
        if !matches!(wait_deadline(|| k.try_wait(), KILL_TIMEOUT), Ok(Some(_))) {
            let _ = k.kill();
        }
        let _ = k.wait();
    }
}
