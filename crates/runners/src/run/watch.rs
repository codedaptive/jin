//! `Watch`: how one run is watched.

use std::time::Duration;

/// The watch settings for one run (spec s11): how often it is sampled, how long a stopped process has before
/// SIGKILL, how often an alive line is printed, and whether its output is passed through to stderr. How long a
/// silent, idle run may go before it is stopped as hung is the check's own `idle_secs`, not a watch setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watch {
    /// How often the run is sampled.
    pub tick: Duration,
    /// How long a process has after SIGTERM before SIGKILL.
    pub kill_grace: Duration,
    /// How often the alive line goes to stderr; `None` prints none.
    pub alive_every: Option<Duration>,
    /// Whether the run's output is also copied to stderr while it runs, as procio's `RunSpec.pass_through` does.
    pub pass_through: bool,
}
