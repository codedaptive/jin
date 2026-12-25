//! `RunReport`: what a logged run returns.

use std::time::{Duration, Instant};

use crate::outcome::Outcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunReport {
    pub outcome: Outcome,
    pub wall: Duration,
    pub cpu: Option<Duration>,
    pub seen: Option<Instant>,
}
