use crate::{Ending, RunError};

impl From<Ending> for RunError {
    fn from(ending: Ending) -> Self {
        Self {
            started: !matches!(ending, Ending::NeverStarted { .. } | Ending::NotStarted { .. }),
            ending,
            kept: Vec::new(),
            faults: Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "from_ending_tests.rs"]
mod tests;
