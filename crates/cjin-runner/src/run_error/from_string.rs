use super::RunError;

impl From<String> for RunError {
    fn from(message: String) -> Self {
        if crate::at_bound(&message) {
            Self::Bounded { message, kept: Vec::new() }
        } else {
            Self::Fatal(message)
        }
    }
}

#[cfg(test)]
#[path = "from_string_tests.rs"]
mod tests;
