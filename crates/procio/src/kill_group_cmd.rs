//! `kill_group_cmd`: the `Cmd` that kills a whole process group.

use std::num::NonZeroU32;

use crate::Cmd;

/// `kill -KILL -- -<pgid>`: SIGKILL to every process in group `pgid`. std has no killpg, so `run` and `stop_tree`
/// stop a group by running the system's `kill` through procio itself. The `--` keeps the negative group id from
/// being read as an option. Non-zero because `kill -- -0` would signal the caller's own group. The `Cmd` has no
/// timeout: `run` then waits for it without starting a group of its own, and `stop_tree` sets one.
pub(crate) fn kill_group_cmd(pgid: NonZeroU32) -> Cmd {
    Cmd { args: vec!["-KILL".into(), "--".into(), format!("-{pgid}").into()], ..Cmd::new("kill") }
}
