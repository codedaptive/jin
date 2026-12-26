use cjin_runner::{ListingError, RunFault};

pub(super) fn listing_fault(error: RunFault, tests: Vec<String>) -> ListingError {
    match error {
        RunFault::Failed(message) => ListingError::Pending { message, tracer_fault: false, tests, stop: None, fault: None },
        RunFault::Stopped(stop, message) => ListingError::Pending { message, tracer_fault: false, tests, stop: Some(stop), fault: None },
    }
}
