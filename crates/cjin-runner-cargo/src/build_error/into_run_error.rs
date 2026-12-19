use super::BuildError;
use cjin_runner::RunError;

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
