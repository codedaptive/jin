use cjin_runner::{Discovery, ListingError, MetFault};

pub(super) fn refused_outcome(
    root: &str, result: Result<Discovery, ListingError>, refusal: Option<MetFault>,
) -> (Result<Discovery, ListingError>, Option<MetFault>) {
    let Some(met) = refusal else { return (result, None) };
    let (message, tests, changed) = match result {
        Ok(discovery) => (met.cause.clone(), discovery.tests, None),
        Err(ListingError::Pending { message, tests, changed, stop: None, fault: None, tracer_fault: false }) => {
                let first = changed.as_ref().map_or(message, |file| {
                    cjin_rows::changed_while(file, cjin_rows::Ran::Listing { root, tests_left: &tests })
                });
                (format!("{first}\n{}", met.cause), tests, changed)
            }
        other => return (other, Some(met)),
    };
    (Err(ListingError::Pending {
        message, tests, changed, stop: None, fault: Some(met), tracer_fault: false,
    }), None)
}

#[cfg(test)]
#[path = "refused_outcome_tests.rs"]
mod tests;
