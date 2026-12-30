use super::ListingError;
use crate::RunFault;

impl From<RunFault> for ListingError {
    fn from(fault: RunFault) -> Self {
        match fault {
            RunFault::Stopped(stop, message) => {
                Self::Pending { message, tracer_reason: None, tests: vec![], stop: Some(stop), faults: vec![], unkept: None }
            }
            RunFault::Failed(message) => Self::Fatal(message),
        }
    }
}

#[cfg(test)]
#[path = "from_run_fault_tests.rs"]
mod tests;
