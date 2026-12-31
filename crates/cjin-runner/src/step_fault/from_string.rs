use super::{StepFault, RunFault};

impl From<String> for StepFault {
    fn from(value: String) -> Self {
        Self::Run(RunFault::Failed(value))
    }
}
