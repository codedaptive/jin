use super::BuildError;

impl From<&str> for BuildError {
    fn from(error: &str) -> Self {
        Self::from(error.to_owned())
    }
}
