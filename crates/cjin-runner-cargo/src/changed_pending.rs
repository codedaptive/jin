use cjin_runner::ListingError;

pub(super) fn changed_pending(root: &str, file: String) -> ListingError {
    ListingError::Pending {
        message: cjin_rows::changed_while(&file, cjin_rows::Ran::Listing { root, tests_left: &[] }),
        unkept: Some(cjin_runner::Unkept::Changed(file)), stop: None, faults: vec![], tracer_reason: None, tests: Vec::new(),
    }
}

#[cfg(test)]
#[path = "changed_pending_tests.rs"]
mod tests;
