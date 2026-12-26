use cjin_runner::{ListingError, RunFault};

pub(super) fn listing_pending(fault: RunFault) -> ListingError {
    match fault {
        RunFault::Failed(message) => ListingError::Pending { message, stop: None, tracer_fault: false, tests: Vec::new(), fault: None },
        stop => stop.into(),
    }
}

#[cfg(test)]
#[path = "listing_pending_tests.rs"]
mod tests;
