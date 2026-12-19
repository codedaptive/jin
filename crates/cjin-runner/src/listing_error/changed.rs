use super::ListingError;

impl ListingError {
    pub fn changed(message: String) -> Self {
        Self::Pending { message, tracer_fault: false, tests: Vec::new() }
    }
}

#[cfg(test)]
#[path = "changed_tests.rs"]
mod tests;
