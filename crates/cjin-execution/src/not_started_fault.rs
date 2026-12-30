use super::Refused;
use cjin_runner::{Ending, MetFault, RunError};

pub(crate) fn not_started_fault(met: MetFault) -> Box<Refused> {
    let mut error = RunError::from(Ending::Fatal(met.fault.error(&met.cause))).with_fault(Some(met));
    error.started = false;
    Box::new(Refused { error, inputs: Vec::new(), launched: None })
}

#[cfg(test)]
#[path = "not_started_fault_tests.rs"]
mod tests;
