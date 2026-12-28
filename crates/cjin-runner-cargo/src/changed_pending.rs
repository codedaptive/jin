use cjin_runner::ListingError;

pub(super) fn changed_pending(root: &str, file: String) -> ListingError {
    ListingError::Pending {
        message: cjin_rows::changed_while(&file, cjin_rows::Ran::Listing { root, tests_left: &[] }),
        changed: Some(file), stop: None, fault: None, tracer_fault: false, tests: Vec::new(),
    }
}

#[cfg(test)]
#[path = "changed_pending_tests.rs"]
mod tests;
