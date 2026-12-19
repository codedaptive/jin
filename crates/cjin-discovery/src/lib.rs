mod classify_listing;
#[cfg(test)]
mod classify_listing_tests;
mod diagnosis;
mod discover_all;
mod discover_picked;
mod enclosing;
mod gone_files;
mod listing_cause;
mod matching_inventory;
mod missing_store;
mod pending_reason;
mod prepare_inventories;
mod record_fatal;
mod record_stop;
mod record_tracer_fault;

pub use discover_all::discover_all;
pub use discover_picked::discover_picked;
pub use matching_inventory::matching_inventory;
pub use missing_store::MissingStore;

use cjin_cases::TestCase;

#[derive(Default, Debug)]
pub struct Refused {
    pub failed: Vec<String>,
    pub tracer_faulted: Vec<String>,
    pub faulted: Vec<(String, String)>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub findings: Vec<String>,
    pub fatal: Option<String>,
    pub store: Option<String>,
    pub visited: Vec<String>,
    pub stopped: Option<(String, String)>,
    pub bounded: Vec<String>,
}
