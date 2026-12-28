use cjin_runner::{ListingError, RunFault, StepFault};

pub(super) fn listing_fault(error: StepFault, tests: Vec<String>) -> ListingError {
    match error {
        StepFault::Tool(_) => error.into(),
        StepFault::Run(RunFault::Failed(message)) => ListingError::Pending { message, tracer_fault: false, tests, stop: None, fault: None, changed: None },
        StepFault::Run(RunFault::Stopped(stop, message)) => ListingError::Pending { message, tracer_fault: false, tests, stop: Some(stop), fault: None, changed: None },
    }
}
