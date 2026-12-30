use super::{save_units::save_units, Cargo};
use cjin_runner::{Discovery, ListingError};

impl Cargo<'_> {
    pub(super) fn settle_listing(&self, root: &str, result: &Result<Discovery, ListingError>) {
        let untracked = self.untracked_failed.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        let listed = self.failed_lists.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        let unread = self.unread_builds.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        let Some(store) = self.reads else { return };
        let kept = match result {
            Ok(_) | Err(ListingError::Failed { .. }) => true,
            Err(ListingError::Pending { stop: None, faults, unkept: None, tracer_reason: None, .. }) => faults.is_empty() && !unread,
            Err(ListingError::Fatal(_)) => !untracked && !listed && !unread,
            _ => false,
        };
        if !kept && self.store.deferred() {
            self.store.listings.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        }
        let finished: Vec<_> = self.listing_builds.lock().unwrap_or_else(|e| e.into_inner())
            .extract_if(.., |batch| batch.roots.remove(root) && (self.store.deferred() || !kept || batch.roots.is_empty())).collect();
        for batch in finished {
            if kept {
                self.store.listing_records(root, |records| {
                    save_units(&mut (&self.store, records), store, &batch.reads, &batch.written);
                });
            } else {
                self.store.drop_build_reads(batch.reads);
            }
        }
    }
}

#[cfg(test)]
#[path = "settle_listing_tests.rs"]
mod tests;
