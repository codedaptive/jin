use super::{changed_pending::changed_pending, Cargo};
use cjin_runner::{ListingError, RunFault, StepFault};

impl Cargo<'_> {
    pub(super) fn traced_failure(&self, root: &str, failure: &StepFault) -> Option<ListingError> {
        let StepFault::Run(RunFault::Failed(message)) = failure else { return None };
        let stashed = self.failed_reads.lock().unwrap_or_else(|e| e.into_inner())
            .remove(root).filter(|saved| &saved.fault == failure)?;
        let evaluator = self.ctx.evaluator;
        let mut read = evaluator.rows_from_reads(
            &stashed.reads, &stashed.kinds, &stashed.unresolved, self.ctx.tracked, &stashed.created,
        );
        if !read.untracked.is_empty() {
            return Some(self.untracked_failure(root, message, &read.untracked));
        }
        if let Some(file) = evaluator.changed_since(&read.rows, stashed.started) {
            return Some(changed_pending(root, file));
        }
        if read.rows.is_empty() {
            return None;
        }
        read.rows.extend(evaluator.list_rows(root));
        Some(ListingError::Failed { message: message.clone(), reads: read.rows })
    }
}
