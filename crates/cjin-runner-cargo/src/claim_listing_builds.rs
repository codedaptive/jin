use crate::Cargo;

impl Cargo<'_> {
    pub(super) fn claim_listing_builds(&self, root: &str) {
        if !self.store.deferred() { return; }
        self.store.listings.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
    }
}

#[cfg(test)]
#[path = "claim_listing_builds_tests.rs"]
mod tests;
