mod build_reads;
mod history;
mod inventories;
#[path = "missing_store.rs"]
mod store;
mod observations;
mod paths;
mod receipts;
mod registration_index;
#[cfg(test)]
mod missing_store_tests;

pub(crate) use store::MissingStore;

impl cjin_store::Store for MissingStore<'_> {}
