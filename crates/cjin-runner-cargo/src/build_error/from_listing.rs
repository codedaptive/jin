use super::BuildError;
use cjin_runner::ListingError;

impl From<ListingError> for BuildError {
    fn from(error: ListingError) -> Self {
        Self::Listing(error)
    }
}
