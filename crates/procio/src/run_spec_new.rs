//! `RunSpec::new`: a run with the default limits.

use std::path::PathBuf;
use std::time::Duration;

use crate::run_spec::RunSpec;
use crate::Cmd;

/// Spec s11's default window: ten minutes, so a long quiet step (a link, a slow test) is not taken for a hang.
const HANG_WINDOW: Duration = Duration::from_secs(600);
/// Time for a process to clean up after SIGTERM before SIGKILL on unix (spec s11): long enough to flush and exit,
/// short enough that a stuck tree does not hold up the stop. Windows has no SIGTERM and does not use it.
const KILL_GRACE: Duration = Duration::from_secs(15);
/// One sample a second: a stop is noticed within a second, and the tree's CPU (the process table on unix) is read
/// rarely enough to cost little.
const TICK: Duration = Duration::from_secs(1);
/// One alive line a minute: a watcher sees the run is moving without its stderr filling up.
const ALIVE_EVERY: Duration = Duration::from_secs(60);

impl RunSpec {
    /// A run of `cmd` with stdout and stderr both logged to `log` (no `stderr_log`), with no wall-clock limit, the
    /// default hang window and no quiet window, grace, tick and alive interval, and pass-through off.
    pub fn new(cmd: Cmd, log: PathBuf) -> Self {
        RunSpec {
            cmd,
            log,
            stderr_log: None,
            limit: None,
            hang_window: HANG_WINDOW,
            quiet: None,
            kill_grace: KILL_GRACE,
            tick: TICK,
            alive_every: Some(ALIVE_EVERY),
            pass_through: false,
        }
    }
}
