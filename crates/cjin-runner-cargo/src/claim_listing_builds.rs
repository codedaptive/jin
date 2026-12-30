use crate::Cargo;

impl Cargo<'_> {
    pub(super) fn claim_listing_builds(&self, root: &str) {
        if !self.store.deferred() { return; }
        let mut batches = self.listing_builds.lock().unwrap_or_else(|e| e.into_inner());
        for batch in batches.iter_mut().filter(|batch| batch.roots.contains(root)) {
            batch.roots.retain(|candidate| candidate == root);
        }
        drop(batches);
        self.store.listings.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
    }
}

#[cfg(test)]
#[path = "claim_listing_builds_tests.rs"]
mod tests;
