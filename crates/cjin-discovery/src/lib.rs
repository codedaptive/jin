mod add_fault;
#[cfg(test)]
#[path = "add_fault_tests.rs"]
mod add_fault_tests;
mod bounded_listing;
#[cfg(test)]
mod bounded_listing_tests;
mod diagnosis;
mod discover_picked;
#[cfg(test)]
mod discover_picked_tests;
#[cfg(test)]
mod discover_picked_staging_tests;
mod draft_inventory;
mod draft_outcome;
mod earlier_of;
#[cfg(test)]
mod earlier_of_tests;
mod enclosing;
mod failed_inventory;
mod fresh_listing;
#[cfg(test)]
mod fresh_listing_tests;
mod gone_files;
#[cfg(test)]
mod gone_files_tests;
mod gone_tests;
mod keep_fatal;
#[cfg(test)]
mod keep_fatal_tests;
mod keep_listing;
mod kept_listing;
mod kept_listings;
#[cfg(test)]
mod kept_listings_tests;
mod list_fresh;
#[cfg(test)]
mod list_fresh_tests;
mod listing_attempt;
mod listing_note;
mod listing_stop;
#[cfg(test)]
mod listing_stop_tests;
mod listing_why;
#[cfg(test)]
mod listing_why_tests;
mod matching_inventory;
#[cfg(test)]
mod matching_inventory_tests;
mod matching_listing;
#[cfg(test)]
mod matching_listing_tests;
mod met_before_stop;
#[cfg(test)]
mod met_before_stop_tests;
mod missing_store;
mod newest_failed_inventory;
#[cfg(test)]
mod newest_failed_inventory_tests;
mod not_kept;
#[cfg(test)]
mod not_kept_tests;
mod notes_for;
#[cfg(test)]
mod notes_for_tests;
mod path_of;
#[cfg(test)]
mod path_of_tests;
mod pending_reason;
mod record_stop;
#[cfg(test)]
mod record_stop_tests;
mod refuse_fatal;
#[cfg(test)]
mod refuse_fatal_tests;
mod refuse_listing;
#[cfg(test)]
mod refuse_listing_tests;
mod refused;
mod save_listing_note;
#[cfg(test)]
mod save_listing_note_tests;
mod staged_listing;
mod stored_listings;
#[cfg(test)]
mod stored_listings_tests;
mod stranded_lines;
#[cfg(test)]
mod stranded_lines_tests;
mod tool_listing;
#[cfg(test)]
mod tool_listing_tests;
mod uncollected_file;
mod uncollected_look;
mod unkept_lines;
#[cfg(test)]
mod unkept_lines_tests;
mod unkept_root;
#[cfg(test)]
mod unkept_root_tests;
mod went_around_in_order;
#[cfg(test)]
mod went_around_in_order_tests;
mod work_stopped_at;
pub use discover_picked::discover_picked;
pub use failed_inventory::FailedInventory;
pub use kept_listing::KeptListing;
pub use kept_listings::kept_listings;
pub use matching_inventory::matching_inventory;
pub use matching_listing::matching_listing;
pub use met_before_stop::met_before_stop;
pub use missing_store::{during_look, in_look, read_only_fault, MissingStore};
pub use newest_failed_inventory::newest_failed_inventory;
pub use notes_for::notes_for;
pub use path_of::path_of;
pub use refused::Refused;
pub use save_listing_note::save_listing_note;
pub use staged_listing::StagedListing;
pub use stranded_lines::stranded_lines;
pub use uncollected_file::UncollectedFile;
pub use unkept_lines::unkept_lines;
pub use went_around_in_order::went_around_in_order;
pub use work_stopped_at::work_stopped_at;

fn listing_text(text: &str) -> &str {
    text.strip_prefix("3:").or_else(|| text.strip_prefix("4:")).unwrap_or(text)
}
