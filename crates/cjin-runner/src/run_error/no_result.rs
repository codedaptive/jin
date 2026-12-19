use crate::{Reason, RunError};

impl RunError {
    pub fn no_result(id: &str, reason: Reason) -> Self {
        Self::Unknown { message: format!("unknown test {id}"), reason }
    }
}

#[cfg(test)]
#[path = "no_result_tests.rs"]
mod tests;
