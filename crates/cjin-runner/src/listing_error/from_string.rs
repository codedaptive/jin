use super::ListingError;

impl From<String> for ListingError {
    fn from(message: String) -> Self {
        Self::Fatal(message)
    }
}

#[cfg(test)]
#[path = "from_string_tests.rs"]
mod tests;
