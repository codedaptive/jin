use std::fmt;
use std::io;

use crate::lock::NestedRun;
use crate::store::PublishError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    Io(String),
    Nested { holder: u32, lock: String },
    Publish(PublishError),
    Run(String),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::Io(error) => write!(f, "cannot use the store: {error}"),
            RunError::Nested { holder, lock } => NestedRun { holder: *holder, lock: lock.clone() }.fmt(f),
            RunError::Publish(error) => write!(f, "{error}"),
            RunError::Run(error) => write!(f, "the run did not finish: {error}"),
        }
    }
}

impl std::error::Error for RunError {}

impl From<io::Error> for RunError {
    fn from(error: io::Error) -> Self {
        match error.get_ref().and_then(|cause| cause.downcast_ref::<NestedRun>()) {
            Some(nested) => RunError::Nested { holder: nested.holder, lock: nested.lock.clone() },
            None => RunError::Io(error.to_string()),
        }
    }
}

impl From<PublishError> for RunError {
    fn from(error: PublishError) -> Self {
        RunError::Publish(error)
    }
}
