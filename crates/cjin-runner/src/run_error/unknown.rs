use crate::RunError;
use cjin_rows::Reason;

impl RunError {
    pub fn unknown(id: &str) -> Self {
        Self::no_result(id, Reason::Unclear, "")
    }
}

#[cfg(test)]
#[path = "unknown_tests.rs"]
mod tests;
