use cjin_runner::ListingError;
use std::time::Instant;

pub fn rank_change(since: Instant, error: ListingError, unkept: ListingError) -> ListingError {
    match (error, unkept) {
        (stop @ ListingError::Pending { stop: Some(_), .. }, _) => stop,
        (ListingError::Pending { tracer_reason, tests, fault, .. },
         ListingError::Pending { message, changed, .. })
            if tracer_reason.is_some() || fault.as_ref().is_some_and(|met| {
                met.fault.reason == "internal" || met.met < since
            }) => {
                ListingError::Pending { message, tracer_reason, tests, stop: None, fault, changed }
            }
        (_, unkept) => unkept,
    }
}
