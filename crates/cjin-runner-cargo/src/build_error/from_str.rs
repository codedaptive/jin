use super::BuildError;

impl From<&str> for BuildError {
    fn from(message: &str) -> Self {
        Self::Failed(message.into())
    }
}
