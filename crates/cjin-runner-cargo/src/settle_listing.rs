use super::{save_units::save_units, Cargo};
use cjin_runner::{Discovery, ListingError};
use cjin_store::BuildReads;
use std::mem;

impl Cargo<'_> {
    pub(super) fn settle_listing(&self, root: &str, result: &Result<Discovery, ListingError>) {
        let untracked = self.untracked_failed.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        let listed = self.failed_lists.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        let unread = self.unread_builds.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        let Some(store) = self.reads else { return };
        let kept = match result {
            Ok(_) | Err(ListingError::Failed { .. }) => true,
            Err(ListingError::Pending { stop: None, faults, unkept: None, tracer_reason: None, .. }) => faults.is_empty() && !unread,
            Err(ListingError::Fatal(_) | ListingError::FatalTool(_)) => !untracked && !listed && !unread,
            _ => false,
        };
        if !kept && self.store.deferred() {
            self.store.listings.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        }
        self.settle_listing_builds(store, root, kept);
    }

    fn settle_listing_builds(&self, store: &dyn BuildReads, root: &str, kept: bool) {
        let deferred = self.store.deferred();
        let save = |reads: &[_], written: &[_]| self.store.listing_records(root, |records| {
            save_units(&mut (&self.store, records), store, reads, written);
        });
        let mut finished = Vec::new();
        self.listing_builds.lock().unwrap_or_else(|e| e.into_inner()).retain_mut(|batch| {
            if !batch.roots.remove(root) { return true; }
            let exhausted = batch.roots.is_empty();
            if deferred && kept {
                save(&batch.reads, &batch.written);
            } else if !batch.kept && (kept || exhausted) {
                finished.push((mem::take(&mut batch.reads), mem::take(&mut batch.written)));
            }
            batch.kept |= kept;
            !exhausted
        });
        for (reads, written) in finished {
            if kept {
                save(&reads, &written);
            } else {
                self.store.drop_build_reads(reads);
            }
        }
    }
}

#[cfg(test)]
#[path = "settle_listing_tests.rs"]
mod tests;
