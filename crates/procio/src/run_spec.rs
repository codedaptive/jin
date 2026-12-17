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
    /// The file the program's stdout is written to, and its stderr too unless `stderr_log` is set.
    pub log: PathBuf,
    /// `None` (the default): stdout and stderr share `log`. `Some(path)`: stdout is written to `log` alone and stderr
    /// to `path`, created or truncated like `log`, so a caller can read stdout with no stderr mixed in.
    pub stderr_log: Option<PathBuf>,
    /// At or past this, Jin stops the tree and the outcome is `OverLimit`; `None` sets no limit.
    pub limit: Option<Duration>,
    /// No output and under 1% CPU for this long, and Jin stops the tree as `Hung`. A zero window holds no CPU
    /// measurement, so the run is never called hung (SPEC-jin s11); no check field sets the window, so zero only
    /// comes from code.
    pub hang_window: Duration,
    /// No output for this long, whatever the CPU, and Jin stops the tree as `Hung`; `None` (the default) sets none.
    pub quiet: Option<Duration>,
    /// On unix, how long a process has after SIGTERM before it gets SIGKILL. Not used on Windows, where a stop
    /// terminates the run's job object at once.
    pub kill_grace: Duration,
    /// How often the run is sampled: the output's length (the log's, plus the stderr log's when set), the tree's
    /// CPU, the limit; each tick that finds the child not ended also copies the new output to stderr when
    /// `pass_through` is on.
    pub tick: Duration,
    /// How often the alive line goes to stderr; `None` prints none.
    pub alive_every: Option<Duration>,
    /// When true, the program's output is also copied to stderr on each tick that finds the child not ended (the
    /// tick that stops the run too), and once more after the loop: the log's new bytes, then the stderr log's when
    /// set. The files are unchanged. Off by default.
    pub pass_through: bool,
}
