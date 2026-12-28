use crate::MetFault;
use cjin_cases::ToolFault;
use std::time::{Duration, Instant};

pub fn own_limit_fault(what: &str, limit: Duration, reason: &str, met: Instant) -> MetFault {
    let m = crate::longer_minutes::longer_minutes(limit);
    MetFault {
        fault: ToolFault::new(reason, format!("[limits] build = \"{m}m\" in jin.toml")),
        cause: format!("{what} was stopped at the {} s deadline, with every process it started.", limit.as_secs()),
        met,
    }
}

#[cfg(test)]
#[path = "own_limit_fault_tests.rs"]
mod tests;
