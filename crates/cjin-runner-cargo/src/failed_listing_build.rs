use super::{plan_fault::plan_fault, Cargo};
use cjin_runner::{ListingError, RunFault, StepFault};
use std::time::{Instant, SystemTime};

impl Cargo<'_> {
    pub(super) fn failed_listing_build(&self, root: &str, started: SystemTime, since: Instant, failure: StepFault) -> ListingError {
        let changed = self.build_changes.lock().unwrap_or_else(|e| e.into_inner()).remove(root)
            .filter(|(error, _)| error == &failure);
        let error = match failure {
            StepFault::Run(RunFault::Stopped(..)) => self.bound_faults.attach_listing(root, failure.into()),
            other => plan_fault(self.store.read_only, other),
        };
        if let Some((_, file)) = changed {
            let unkept = ListingError::Pending {
                message: cjin_rows::changed_while(&file, cjin_rows::Ran::Listing { root, tests_left: &[] }),
                changed: Some(file), stop: None, fault: None, tracer_fault: false, tests: Vec::new(),
            };
            return cjin_execution::rank_change(since, error, unkept);
        }
        self.ctx.changed_first(started, since, root, &[], &[], error)
    }
}

#[cfg(test)]
#[path = "failed_listing_build_tests.rs"]
mod tests;
