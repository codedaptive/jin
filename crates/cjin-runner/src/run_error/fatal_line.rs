use crate::{Ending, RunError};

impl RunError {
    pub fn fatal_line(&self) -> Option<String> {
        let Ending::Fatal(message) = &self.ending else { return None };
        Some(match self.faults.first() {
            Some(met) => met.fault.error(&met.cause),
            None => message.clone(),
        })
    }
}

#[cfg(test)]
#[path = "fatal_line_tests.rs"]
mod tests;
