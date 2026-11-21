//! `RunReport`: what a logged run returns.

use std::time::Duration;

use crate::outcome::Outcome;

/// How the run ended, how long it took and the CPU its process tree used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunReport {
    pub outcome: Outcome,
    /// Wall-clock time from the start to the end of the run.
    pub wall: Duration,
    /// The tree's CPU time as sampled from the process table; `None` when the table could not be read.
    pub cpu: Option<Duration>,
}
