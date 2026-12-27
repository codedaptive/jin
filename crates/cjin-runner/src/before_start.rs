use crate::{Ending, RunError};

pub fn before_start(error: impl Into<RunError>) -> RunError {
    match error.into() {
        RunError { ending: Ending::Bounded { message, stop }, faults, .. } => {
            RunError::from(Ending::NeverStarted { message, stop }).with_fault(faults.into_iter().next())
        }
        error => error,
    }
}

#[cfg(test)]
#[path = "before_start_tests.rs"]
mod tests;
