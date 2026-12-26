use crate::{BoundFaults, RunError, StopKind};

impl BoundFaults {
    pub fn attach_run(&self, key: &str, error: RunError) -> RunError {
        match error {
            RunError::Bounded { message, stop: stop @ StopKind::Bound, kept, fault: None } => {
                RunError::Bounded { message, stop, kept, fault: self.take(key) }
            }
            error => error,
        }
    }
}
