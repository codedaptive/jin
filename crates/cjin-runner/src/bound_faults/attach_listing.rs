use crate::{BoundFaults, ListingError, StopKind};

impl BoundFaults {
    pub fn attach_listing(&self, key: &str, error: ListingError) -> ListingError {
        match error {
            ListingError::Pending { message, tracer_reason, changed, tests, stop: stop @ Some(StopKind::Bound), fault: None } => {
                ListingError::Pending { message, tracer_reason, changed, tests, stop, fault: self.take(key) }
            }
            error => error,
        }
    }
}
