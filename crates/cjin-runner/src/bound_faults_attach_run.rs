use crate::{BoundFaults, RunError};

impl BoundFaults {
    pub fn attach_run(&self, key: &str, error: RunError) -> RunError {
        match error {
            RunError::Bounded { message, kept, fault: None } if crate::at_bound(&message) => {
                RunError::Bounded { message, kept, fault: self.take(key) }
            }
            error => error,
        }
    }
}
