use super::Refused;
use cjin_cases::ToolFault;
use cjin_runner::{Ending, MetFault, RunError, TestRun};
use std::time::Instant;

pub fn cover_fault((fault, cause): (ToolFault, String), launched: Option<TestRun>) -> Box<Refused> {
    let error = RunError::from(Ending::Fatal(fault.error(&cause)))
        .with_fault(Some(MetFault { fault, cause, met: Instant::now() }));
    Box::new(Refused { error, inputs: Vec::new(), launched })
}

#[cfg(test)]
#[path = "cover_fault_tests.rs"]
mod tests;
