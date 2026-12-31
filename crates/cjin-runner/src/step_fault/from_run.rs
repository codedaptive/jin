use super::{StepFault, RunFault};

impl From<RunFault> for StepFault {
    fn from(value: RunFault) -> Self {
        Self::Run(value)
    }
}
