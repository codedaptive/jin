use super::BuildError;

impl From<String> for BuildError {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}
