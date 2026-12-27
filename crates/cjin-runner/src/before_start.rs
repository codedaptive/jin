use crate::RunError;

pub fn before_start(error: impl Into<RunError>) -> RunError {
    match error.into() {
        RunError::Bounded { message, stop, fault, .. } => RunError::NeverStarted { message, stop, fault },
        error => error,
    }
}

#[cfg(test)]
#[path = "before_start_tests.rs"]
mod tests;
