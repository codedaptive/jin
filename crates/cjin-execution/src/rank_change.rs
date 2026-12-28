use cjin_runner::ListingError;
use std::time::Instant;

pub fn rank_change(since: Instant, error: ListingError, unkept: ListingError) -> ListingError {
    match (error, unkept) {
        (stop @ ListingError::Pending { stop: Some(_), .. }, _) => stop,
        (ListingError::Pending { message, tracer_fault, tests, fault, .. },
         ListingError::Pending { message: not_kept, changed, .. })
            if tracer_fault || fault.as_ref().is_some_and(|met| {
                met.fault.reason == "internal" || met.met < since
            }) => {
                ListingError::Pending {
                    message: format!("{not_kept}\n{message}"),
                    tracer_fault, tests, stop: None, fault, changed,
                }
            }
        (_, unkept) => unkept,
    }
}
