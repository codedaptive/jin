use crate::{MetFault, RunError};

impl RunError {
    pub fn with_fault(mut self, fault: Option<MetFault>) -> Self {
        if let Some(fault) = fault {
            self.faults.push(fault);
        }
        self
    }
}

#[cfg(test)]
#[path = "with_fault_tests.rs"]
mod tests;
