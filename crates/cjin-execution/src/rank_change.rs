use super::listing_ended::listing_ended;
use cjin_cases::NO_TEMP_FOLDER;
use cjin_runner::ListingError;
use std::time::Instant;

pub fn rank_change(since: Instant, error: ListingError, unkept: ListingError) -> ListingError {
    match (error, unkept) {
        (ending, _) if listing_ended(&ending) => ending,
        (ListingError::Pending { tracer_reason, tests, mut faults, .. },
         ListingError::Pending { message, unkept, faults: marks, .. })
            if tracer_reason.is_some() || faults.iter().any(|met| {
                matches!(met.fault.reason.as_str(), "internal" | NO_TEMP_FOLDER) || met.met < since
            }) => {
                faults.extend(marks.into_iter().filter(|met| met.fault.reason == NO_TEMP_FOLDER));
                faults.sort_by_key(|met| (met.met, met.fault.reason != NO_TEMP_FOLDER));
                let mut no_temp_folder_met = false;
                faults.retain(|met| {
                    met.fault.reason != NO_TEMP_FOLDER || !std::mem::replace(&mut no_temp_folder_met, true)
                });
                ListingError::Pending { message, tracer_reason, tests, stop: None, faults, unkept }
            }
        (_, unkept) => unkept,
    }
}
