use std::time::{Duration, Instant};

use crate::outcome::Outcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunReport {
    pub outcome: Outcome,
    pub ended_by_jin: bool,
    pub wall: Duration,
    pub cpu: Option<Duration>,
    pub seen: Option<Instant>,
    pub limit_met: Option<Instant>,
    pub start_failed: Option<Instant>,
    pub tracer_fault: Option<(Instant, String)>,
    pub no_temp_folder: Option<crate::NoTempFolder>,
}
