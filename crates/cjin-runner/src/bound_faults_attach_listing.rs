use crate::{BoundFaults, ListingError};

impl BoundFaults {
    pub fn attach_listing(&self, key: &str, error: ListingError) -> ListingError {
        match error {
            ListingError::Pending { message, tracer_fault, tests, fault: None } if crate::at_bound(&message) => {
                ListingError::Pending { message, tracer_fault, tests, fault: self.take(key) }
            }
            error => error,
        }
    }
}
