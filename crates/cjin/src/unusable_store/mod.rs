mod build_reads;
mod history;
mod inventories;
mod observations;
mod paths;
mod receipts;
mod registration_index;

pub(crate) struct UnusableStore(pub(crate) String);

impl cjin_store::Store for UnusableStore {}

#[cfg(test)]
mod unusable_store_tests;
