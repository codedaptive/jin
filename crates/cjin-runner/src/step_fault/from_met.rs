use super::{StepFault, MetFault};

impl From<MetFault> for StepFault {
    fn from(value: MetFault) -> Self {
        Self::Tool(value)
    }
}
