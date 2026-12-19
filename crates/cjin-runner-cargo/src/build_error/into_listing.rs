use super::BuildError;
use cjin_runner::ListingError;

impl From<BuildError> for ListingError {
    fn from(error: BuildError) -> Self {
        match error {
            BuildError::Listing(error) => error,
            BuildError::Changed(message) => Self::Pending { message, tracer_fault: false, tests: Vec::new() },
        }
    }
}
