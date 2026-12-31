use cjin_cases::ToolFault;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetFault {
    pub fault: ToolFault,
    pub cause: String,
    pub met: Instant,
}

impl MetFault {
    pub fn new(tool: &str, command: &str, cause: &str, reason: &str, met: Instant) -> Self {
        Self {
            fault: ToolFault::new(reason, crate::fault::slower_path(tool, command, reason)),
            cause: format!("{tool}: {command}: {cause}"),
            met,
        }
    }
}

#[cfg(test)]
#[path = "met_fault_tests.rs"]
mod tests;
