use cjin_runner::MetFault;
use std::time::Instant;

pub(crate) fn listing_incomplete(tool: &str, command: &str, why: &str, met: Instant) -> MetFault {
    MetFault {
        fault: cjin_cases::ToolFault::listing_incomplete(),
        cause: format!("{tool}: {command}: {why}"),
        met,
    }
}
