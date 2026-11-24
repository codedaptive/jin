//! `ProcessRow`: one row of the process table, read from `ps` or, on Linux, from `/proc`.

use std::time::Duration;

/// One process: its id, its parent's id, its process group's id, whether it is a zombie (ended, not yet reaped) and
/// the CPU time it used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProcessRow {
    pub pid: u32,
    pub ppid: u32,
    pub pgid: u32,
    pub zombie: bool,
    pub cpu: Duration,
}
