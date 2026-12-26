use super::ListingError;

impl From<String> for ListingError {
    fn from(error: String) -> Self {
        if crate::at_bound(&error) || crate::ended_by_stop(&error) {
            Self::Pending { message: error, tracer_fault: false, tests: Vec::new(), fault: None }
        } else {
            Self::Fatal(error)
        }
    }
}

#[cfg(test)]
#[path = "from_string_tests.rs"]
mod tests;
