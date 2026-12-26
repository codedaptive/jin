mod build_reads;
#[cfg(test)]
mod build_reads_tests;
mod history;
mod inventories;
mod latch_kind;
#[path = "missing_store.rs"]
mod store;
mod observations;
mod on_clock;
mod paths;
mod receipts;
mod registration_index;
mod save_failed;
#[cfg(test)]
mod save_failed_tests;
mod saved_listings;
#[cfg(test)]
mod saved_listings_tests;
mod unusable_at;
#[cfg(test)]
mod missing_store_tests;
#[cfg(test)]
mod history_tests;
#[cfg(test)]
mod observations_tests;
#[cfg(test)]
mod receipts_tests;

pub use store::MissingStore;

impl cjin_store::Store for MissingStore<'_> {
    fn set_aside(&self) -> Option<cjin_store::SetAside> {
        self.inner.set_aside()
    }

    fn first_commit(&self) -> Result<Option<String>, String> {
        let mut answer = None;
        self.read(|store| answer.insert(store.first_commit()).clone());
        answer.unwrap_or_else(|| self.said().map_or(Ok(None), Err))
    }
}
