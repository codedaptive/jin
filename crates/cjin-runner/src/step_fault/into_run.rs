use crate::{Ending, RunError, StepFault};

impl From<StepFault> for RunError {
    fn from(step: StepFault) -> Self {
        match step {
            StepFault::Run(run) => run.into(),
            StepFault::Tool(met) => RunError::from(Ending::Fatal(met.cause.clone())).with_fault(Some(met)),
        }
    }
}
