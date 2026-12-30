use crate::{Outcome, RunReport};
use std::time::Duration;

pub(crate) const NOT_LAUNCHED: RunReport = RunReport {
    outcome: Outcome::NotLaunched,
    wall: Duration::ZERO,
    cpu: None,
    seen: None,
    limit_met: None,
    start_failed: None,
    tracer_fault: None,
    ended_by_jin: false,
    no_temp_folder: None,
};
