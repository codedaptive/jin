use super::{changed_pending::changed_pending, listing_lock_evidence::listing_lock_evidence, Cargo};
use cjin_rows::RunEvidence;
use cjin_runner::{ListingError, RunFault, StepFault};
use std::sync::Arc;

impl Cargo<'_> {
    pub(super) fn traced_failure(&self, root: &str, failure: &StepFault) -> (Option<ListingError>, Option<Arc<RunEvidence>>) {
        let evaluator = self.ctx.evaluator;
        let listing_evidence = |evidence| {
            let workspace = self.workspaces.lock().unwrap_or_else(|e| e.into_inner())
                .get(root).and_then(|found| found.as_ref().ok().cloned());
            listing_lock_evidence(evaluator.top(), workspace.as_deref(),
                &self.own_locks.lock().unwrap_or_else(|e| e.into_inner()), evidence)
        };
        let StepFault::Run(RunFault::Failed(message)) = failure else { return (None, listing_evidence(None)) };
        let Some(stashed) = self.failed_reads.lock().unwrap_or_else(|e| e.into_inner())
            .remove(root).filter(|saved| &saved.fault == failure) else { return (None, listing_evidence(None)) };
        let mut read = evaluator.rows_from_reads(
            &stashed.reads, &stashed.kinds, &stashed.unresolved, self.ctx.tracked, &stashed.evidence.created,
        );
        let evidence = listing_evidence(Some(Arc::new(stashed.evidence)));
        if !read.untracked.is_empty() {
            return (Some(self.untracked_failure(root, message, &read.untracked)), evidence);
        }
        if let Some(file) = evaluator.changed_since(&read.rows, stashed.started, evidence.as_deref()) {
            return (Some(changed_pending(root, file)), evidence);
        }
        if read.rows.is_empty() {
            return (None, evidence);
        }
        read.rows.extend(evaluator.list_rows(root));
        (Some(ListingError::Failed { message: message.clone(), reads: read.rows }), evidence)
    }
}

#[cfg(test)]
#[path = "traced_failure_tests.rs"]
mod tests;
