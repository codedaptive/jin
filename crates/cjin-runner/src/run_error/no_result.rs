use crate::{Ending, RunError, UnknownMessage};
use cjin_rows::Reason;

impl RunError {
    pub fn no_result(id: &str, reason: Reason, output: &str) -> Self {
        Self::from(Ending::Unknown { message: UnknownMessage::build(id, output), reason })
    }
}

#[cfg(test)]
#[path = "no_result_tests.rs"]
mod tests;
