use crate::call_store::CallStore;
use cjin_runner::BuildRecords;

#[cfg(test)]
#[path = "listing_records_tests.rs"]
mod tests;

impl CallStore<'_> {
    pub(super) fn listing_records(&self, root: &str, save: impl FnOnce(&mut BuildRecords)) {
        if self.deferred() {
            let mut listings = self.listings.lock().unwrap_or_else(|e| e.into_inner());
            save(listings.entry(root.into()).or_default());
        } else {
            save(&mut BuildRecords::default());
        }
    }
}
