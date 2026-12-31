use cjin_runner::ListingError;

pub(super) fn listing_ended(error: &ListingError) -> bool {
    let ListingError::Pending { stop, faults, .. } = error else { return false };
    stop.is_some() || faults.iter().any(|met| matches!(met.fault.reason.as_str(), "listing-timeout" | "build-timeout"))
}
