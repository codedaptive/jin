use super::{changed_pending::changed_pending, plan_fault::plan_fault, Cargo};
use cjin_runner::{ListingError, RunFault, StepFault};
use std::time::{Instant, SystemTime};

impl Cargo<'_> {
    pub(super) fn failed_listing_build(&self, root: &str, started: SystemTime, since: Instant, failure: StepFault) -> ListingError {
        let changed = self.build_changes.lock().unwrap_or_else(|e| e.into_inner()).remove(root)
            .filter(|(error, _)| error == &failure);
        let (traced, evidence) = self.traced_failure(root, &failure);
        let error = traced.unwrap_or_else(|| {
            self.unread_builds.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_owned());
            match failure {
                StepFault::Run(RunFault::Stopped(..)) => self.bound_faults.attach_listing(root, failure.into()),
                other => plan_fault(self.store.read_only, other),
            }
        });
        if let Some((_, file)) = changed {
            return cjin_execution::rank_change(since, error, changed_pending(root, file));
        }
        let events = self.listing_events();
        cjin_execution::Execution { events: Some(&events), ..self.ctx }
            .changed_first(started, since, root, &[], &[], error, evidence.as_deref())
    }
}

#[cfg(test)]
#[path = "failed_listing_build_tests.rs"]
mod tests;
