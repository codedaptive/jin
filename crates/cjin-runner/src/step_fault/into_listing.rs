use crate::{ListingError, StepFault};

impl From<StepFault> for ListingError {
    fn from(step: StepFault) -> Self {
        match step {
            StepFault::Run(run) => run.into(),
            StepFault::Tool(met) => Self::Pending {
                message: met.cause.clone(), faults: vec![met], stop: None,
                tracer_reason: None, tests: vec![], unkept: None,
            },
        }
    }
}
