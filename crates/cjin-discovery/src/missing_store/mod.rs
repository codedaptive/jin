mod build_reads;
mod history;
#[cfg(test)]
mod history_tests;
mod inventories;
mod latch_kind;
pub(crate) mod look;
#[path = "missing_store.rs"]
mod store;
mod observations;
mod paths;
mod receipts;
mod registration_index;
#[cfg(test)]
mod missing_store_tests;

pub use store::MissingStore;

impl cjin_store::Store for MissingStore<'_> {}
