use crate::Refused;
use cjin_runner::RunError;

impl Refused {
    pub fn into_error(mut self) -> RunError {
        if let RunError::Pending { reads, .. } = &mut self.error {
            *reads = self.inputs;
        }
        self.error
    }
}

#[cfg(test)]
#[path = "into_error_tests.rs"]
mod tests;
