use cjin_runner::{ListingError, RunFault, StepFault};

pub(super) fn listing_fault(error: StepFault, tests: Vec<String>) -> ListingError {
    match error {
        StepFault::Tool(_) => error.into(),
        StepFault::Run(RunFault::Failed(message)) => ListingError::Fatal(message),
        StepFault::Run(RunFault::Stopped(stop, message)) => ListingError::Pending { message, tracer_reason: None, tests, stop: Some(stop), faults: vec![], unkept: None },
    }
}
