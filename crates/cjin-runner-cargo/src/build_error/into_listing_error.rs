use super::BuildError;
use cjin_runner::ListingError;

impl From<BuildError> for ListingError {
    fn from(error: BuildError) -> Self {
        match error {
            BuildError::Failed(message) | BuildError::Changed(message) => Self::Fatal(message),
        }
    }
}
