use super::MissingStore;
use cjin_runner::BuildRecords;
use store_memory::Memory;

#[test]
fn has_listing_draft_names_only_an_opened_source_until_it_is_taken() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    assert!(!store.has_listing_draft("py:a"));
    store.open_listing_draft("py:a", BuildRecords::default);
    assert!(store.has_listing_draft("py:a"));
    assert!(!store.has_listing_draft("py:b"));
    assert!(store.take_listing_draft("py:a").is_some());
    assert!(!store.has_listing_draft("py:a"));
}

#[test]
fn has_listing_draft_is_false_without_settlement_and_takes_no_builds() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    store.open_listing_draft("py:a", || unreachable!());
    assert!(!store.has_listing_draft("py:a"));
}
