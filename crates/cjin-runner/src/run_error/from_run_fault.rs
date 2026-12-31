use crate::{Ending, RunError, RunFault};

impl From<RunFault> for RunError {
    fn from(fault: RunFault) -> Self {
        match fault {
            RunFault::Stopped(stop, message) => Self::from(Ending::Bounded { message, stop }),
            RunFault::Failed(message) => Self::from(Ending::Fatal(message)),
        }
    }
}

#[cfg(test)]
#[path = "from_run_fault_tests.rs"]
mod tests;
