mod build_reads;
#[cfg(test)]
mod build_reads_tests;
mod draft_listing_inventory;
mod during_look;
mod has_listing_draft;
#[cfg(test)]
mod has_listing_draft_tests;
mod history;
mod in_look;
mod inventories;
mod latch_kind;
mod latest_listing_end;
#[cfg(test)]
mod latest_listing_end_tests;
#[path = "missing_store.rs"]
mod store;
mod note_listing_end;
mod observations;
mod observations_checked;
#[cfg(test)]
mod observations_checked_tests;
mod on_clock;
mod open_listing_draft;
#[cfg(test)]
mod open_listing_draft_tests;
mod paths;
mod read_only_fault;
#[cfg(test)]
mod read_only_fault_tests;
mod receipts;
mod registration_index;
mod save_failed;
#[cfg(test)]
mod save_failed_tests;
mod save_listing_unsettled;
#[cfg(test)]
mod save_listing_unsettled_tests;
mod saved_listings;
#[cfg(test)]
mod saved_listings_tests;
mod settle_staged;
#[cfg(test)]
mod settle_staged_tests;
mod take_listing_draft;
mod take_staged_listings;
#[cfg(test)]
mod take_staged_listings_tests;
mod unless_refused;
#[cfg(test)]
mod unless_refused_tests;
mod unusable_at;
mod with_listing_rows;
mod with_listing_watch;
#[cfg(test)]
mod with_listing_watch_tests;
mod with_settlement;
#[cfg(test)]
mod with_settlement_tests;
#[cfg(test)]
mod missing_store_tests;
#[cfg(test)]
mod history_tests;
#[cfg(test)]
mod during_look_tests;
#[cfg(test)]
mod observations_tests;
#[cfg(test)]
mod receipts_tests;

pub use in_look::in_look;
pub use during_look::during_look;
pub use read_only_fault::read_only_fault;
pub use store::MissingStore;

impl cjin_store::Store for MissingStore<'_> {
    fn set_aside(&self) -> Option<cjin_store::SetAside> {
        self.inner.set_aside()
    }

    fn first_commit(&self) -> Result<cjin_store::FirstCommit, String> {
        let mut answer = None;
        self.read(|store| answer.insert(store.first_commit()).clone());
        answer.unwrap_or_else(|| self.said().map_or(Ok(cjin_store::FirstCommit::None), Err))
    }
}
