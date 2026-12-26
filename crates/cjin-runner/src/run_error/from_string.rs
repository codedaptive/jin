use super::RunError;

impl From<String> for RunError {
    fn from(message: String) -> Self {
        Self::Fatal(message)
    }
}

#[cfg(test)]
#[path = "from_string_tests.rs"]
mod tests;
