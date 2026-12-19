use super::BuildError;

impl From<String> for BuildError {
    fn from(error: String) -> Self {
        Self::Listing(error.into())
    }
}
