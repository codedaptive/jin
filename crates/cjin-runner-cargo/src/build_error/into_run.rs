use super::BuildError;
use crate::build_message::build_message;
use cjin_runner::RunError;

impl From<BuildError> for RunError {
    fn from(error: BuildError) -> Self {
        match error {
            BuildError::Listing(error) => Self::from(build_message(&error)),
            BuildError::Changed(message) => Self::Pending {
                message, fault: None, tracer_fault: false, tree_changed: true,
                retry_on_change: None, reads: Vec::new(),
            },
        }
    }
}
