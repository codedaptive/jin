use crate::{Reason, RunError};

impl RunError {
    pub fn unknown(id: &str) -> Self {
        Self::no_result(id, Reason::Unclear)
    }
}

#[cfg(test)]
#[path = "unknown_tests.rs"]
mod tests;
