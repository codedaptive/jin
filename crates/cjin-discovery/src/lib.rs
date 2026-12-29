mod add_fault;
#[cfg(test)]
#[path = "add_fault_tests.rs"]
mod add_fault_tests;
mod bounded_listing;
#[cfg(test)]
mod bounded_listing_tests;
mod diagnosis;
mod discover_picked;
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
mod listing_stop;
#[cfg(test)]
mod listing_stop_tests;
mod listing_why;
#[cfg(test)]
mod listing_why_tests;
mod matching_inventory;
mod matching_listing;
#[cfg(test)]
mod matching_listing_tests;
mod met_before_stop;
#[cfg(test)]
mod met_before_stop_tests;
mod missing_store;
mod not_kept;
#[cfg(test)]
mod not_kept_tests;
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
mod stranded_lines;
#[cfg(test)]
mod stranded_lines_tests;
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
pub use matching_inventory::matching_inventory;
pub use matching_listing::matching_listing;
pub use met_before_stop::met_before_stop;
pub use missing_store::{during_look, in_look, read_only_fault, MissingStore};
pub use refused::Refused;
pub use stranded_lines::stranded_lines;
pub use uncollected_file::UncollectedFile;
pub use unkept_lines::unkept_lines;
pub use went_around_in_order::went_around_in_order;
pub use work_stopped_at::work_stopped_at;

fn listing_text(text: &str) -> &str {
    text.strip_prefix("3:").or_else(|| text.strip_prefix("4:")).unwrap_or(text)
}
