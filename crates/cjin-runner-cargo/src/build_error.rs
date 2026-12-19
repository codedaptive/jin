use cjin_runner::{ListingError, RunError};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum BuildError {
    Failed(String),
    Changed(String),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failed(message) | Self::Changed(message) => f.write_str(message),
        }
    }
}

impl From<String> for BuildError {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}

impl From<&str> for BuildError {
    fn from(message: &str) -> Self {
        Self::Failed(message.into())
    }
}

impl From<BuildError> for RunError {
    fn from(error: BuildError) -> Self {
        match error {
            BuildError::Failed(message) => Self::Fatal(message),
            BuildError::Changed(message) => Self::Pending {
                message, fault: None, tracer_fault: false, tree_changed: true,
                retry_on_change: None, reads: Vec::new(),
            },
        }
    }
}

impl From<BuildError> for ListingError {
    fn from(error: BuildError) -> Self {
        match error {
            BuildError::Failed(message) | BuildError::Changed(message) => Self::Fatal(message),
        }
    }
}
