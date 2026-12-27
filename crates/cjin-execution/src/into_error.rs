use crate::Refused;
use cjin_runner::{Ending, RunError};

impl Refused {
    pub fn into_error(mut self) -> RunError {
        if let Ending::Pending { reads, .. } = &mut self.error.ending {
            *reads = self.inputs;
        }
        self.error
    }
}

#[cfg(test)]
#[path = "into_error_tests.rs"]
mod tests;
