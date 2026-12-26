use super::RunError;
use crate::RunFault;

impl From<RunFault> for RunError {
    fn from(fault: RunFault) -> Self {
        match fault {
            RunFault::Stopped(stop, message) => Self::Bounded { message, stop, kept: vec![], fault: None },
            RunFault::Failed(message) => Self::Fatal(message),
        }
    }
}

#[cfg(test)]
#[path = "from_run_fault_tests.rs"]
mod tests;
