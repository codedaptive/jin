//! `RunSpec`: what a logged run starts and how it watches it.

use std::path::PathBuf;
use std::time::Duration;

use crate::Cmd;

/// The program and how to run it. `cmd.stdin` and `cmd.timeout` are not used: the program's stdin is null, and
/// `limit` is the wall-clock limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSpec {
    /// The program, its arguments, folder and environment.
    pub cmd: Cmd,
    /// The file the program's stdout and stderr are both written to.
    pub log: PathBuf,
    /// At or past this, Tensile stops the tree and the outcome is `OverLimit`; `None` sets no limit.
    pub limit: Option<Duration>,
    /// No output and under 1% CPU for this long, and Tensile stops the tree as `Hung`.
    pub hang_window: Duration,
    /// How long a process has after SIGTERM before it gets SIGKILL.
    pub kill_grace: Duration,
    /// How often the run is sampled: the log's length, the process table, the limit; each tick that keeps the run
    /// going also copies the new output to stderr when `pass_through` is on.
    pub tick: Duration,
    /// How often the alive line goes to stderr; `None` prints none.
    pub alive_every: Option<Duration>,
    /// When true, the program's output is also copied to stderr on each tick that keeps the run going, and once
    /// at the run's end; the log is unchanged. Off by default.
    pub pass_through: bool,
}
