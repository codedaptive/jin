use crate::{MetFault, RunError, TestRun};

impl RunError {
    pub fn unfinished(fault: MetFault, mut kept: Vec<Option<TestRun>>) -> Self {
        for run in kept.iter_mut().flatten() {
            run.fault = None;
        }
        Self::Unfinished {
            message: format!("{}: no result; the next call runs it", fault.cause),
            kept,
            fault: Some(fault),
        }
    }
}

#[cfg(test)]
#[path = "unfinished_tests.rs"]
mod tests;
