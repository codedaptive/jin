use super::{changed_pending::changed_pending, Cargo};
use cjin_runner::{ListingError, RunFault, StepFault};
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn traced_failure(&self, root: &str, failure: &StepFault) -> Option<ListingError> {
        let StepFault::Run(RunFault::Failed(message)) = failure else { return None };
        let stashed = self.failed_reads.lock().unwrap_or_else(|e| e.into_inner())
            .remove(root).filter(|saved| &saved.fault == failure)?;
        let evaluator = self.ctx.evaluator;
        let mut read = evaluator.rows_from_reads(&stashed.reads, &stashed.kinds, self.ctx.tracked, &stashed.created);
        if !read.untracked.is_empty() {
            let mut detail = message.clone();
            let mut seen = BTreeSet::new();
            for path in &read.untracked {
                if seen.insert(path) {
                    detail.push('\n');
                    detail.push_str(path);
                    detail.push_str(" was read by the Cargo build, and git does not track it.");
                }
            }
            self.untracked_failed.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_owned());
            return Some(ListingError::Fatal(detail));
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
