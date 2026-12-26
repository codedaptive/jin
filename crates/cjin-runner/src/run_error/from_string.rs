use super::RunError;

impl From<String> for RunError {
    fn from(message: String) -> Self {
        if crate::at_bound(&message) || crate::ended_by_stop(&message) {
            Self::Bounded { message, kept: Vec::new(), fault: None }
        } else {
            Self::Fatal(message)
        }
    }
}

#[cfg(test)]
#[path = "from_string_tests.rs"]
mod tests;
