use crate::{BoundFaults, Ending, RunError, StopKind};

impl BoundFaults {
    pub fn attach_run(&self, key: &str, error: RunError) -> RunError {
        match error.ending {
            Ending::Bounded { stop: StopKind::Bound, .. } | Ending::NeverStarted { stop: StopKind::Bound, .. }
                if error.faults.is_empty() => error.with_fault(self.take(key)),
            _ => error,
        }
    }
}
