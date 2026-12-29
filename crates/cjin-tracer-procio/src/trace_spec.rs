use procio::{Cmd, RunSpec};
use std::path::PathBuf;
use std::time::Duration;

pub(crate) fn trace_spec(cmd: Cmd, log: PathBuf, limit: Duration, quiet: Option<Duration>) -> RunSpec {
    RunSpec {
        cmd,
        log,
        stderr_log: None,
        limit: Some(limit),
        hang_window: Duration::ZERO,
        quiet,
        kill_grace: Duration::from_secs(2),
        tick: Duration::from_millis(50),
        alive_every: None,
        pass_through: false,
    }
}
