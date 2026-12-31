use crate::{BoundFaults, ListingError, StopKind};

impl BoundFaults {
    pub fn attach_listing(&self, key: &str, mut error: ListingError) -> ListingError {
        if let ListingError::Pending { stop: Some(StopKind::Bound), faults, .. } = &mut error {
            if faults.is_empty() {
                faults.extend(self.take(key));
            }
        }
        error
    }
}
