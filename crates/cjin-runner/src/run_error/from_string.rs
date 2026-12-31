use crate::{Ending, RunError};

impl From<String> for RunError {
    fn from(message: String) -> Self {
        Self::from(Ending::Fatal(message))
    }
}

#[cfg(test)]
#[path = "from_string_tests.rs"]
mod tests;
