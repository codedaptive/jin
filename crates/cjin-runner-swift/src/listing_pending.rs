use cjin_runner::{ListingError, RunFault, StepFault};

pub(super) fn listing_pending(fault: StepFault) -> ListingError {
    match fault {
        StepFault::Run(RunFault::Failed(message)) => ListingError::Pending {
            message, stop: None, tracer_reason: None, tests: Vec::new(), faults: vec![], unkept: None,
        },
        other => other.into(),
    }
}

#[cfg(test)]
#[path = "listing_pending_tests.rs"]
mod tests;
