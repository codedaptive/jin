//! `KILL_TIMEOUT`: the time limit for every `kill` procio runs.
//!
//! No sibling tests: `kill_group_cmd_tests` and `signal_cmd_tests` pin its value on the `Cmd`s that carry it.

use std::time::Duration;

/// The time limit for every `kill` procio runs: the group kill of `kill_group_cmd` and the one-pid signal of
/// `signal_cmd`. `kill` gets no input and ends at once; the bound only stops a stuck `kill` from holding a stop,
/// since `run` waits forever without one. 10 s is far longer than it needs.
pub(crate) const KILL_TIMEOUT: Duration = Duration::from_secs(10);
