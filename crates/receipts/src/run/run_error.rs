use std::fmt;
use std::io;

use crate::store::PublishError;

/// Why a call under the lock gave no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// The lock, the store or a start mark could not be read or written.
    Io(String),
    /// The run's receipt could not be published.
    Publish(PublishError),
    /// The run itself did not finish; the text is the run's own.
    Run(String),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::Io(error) => write!(f, "cannot use the store: {error}"),
            RunError::Publish(error) => write!(f, "{error}"),
            RunError::Run(error) => write!(f, "the run did not finish: {error}"),
        }
    }
}

impl std::error::Error for RunError {}

impl From<io::Error> for RunError {
    fn from(error: io::Error) -> Self {
        RunError::Io(error.to_string())
    }
}

impl From<PublishError> for RunError {
    fn from(error: PublishError) -> Self {
        RunError::Publish(error)
    }
}
