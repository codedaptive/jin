use super::MissingStore;
use cjin_runner::BuildRecords;
use std::time::{Instant, SystemTime};
use store_memory::Memory;

#[test]
fn has_listing_draft_names_only_an_opened_source_until_it_is_taken() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    assert!(!store.has_listing_draft("py:a"));
    let started = (SystemTime::now(), Instant::now());
    let ended = (Instant::now(), SystemTime::now());
    store.open_listing_draft("py:a", started, ended, vec![], (&[], Default::default()), &|| None, BuildRecords::default).unwrap();
    assert!(store.has_listing_draft("py:a"));
    assert!(!store.has_listing_draft("py:b"));
    assert!(store.take_listing_draft("py:a").is_some());
    assert!(!store.has_listing_draft("py:a"));
}

#[test]
fn has_listing_draft_is_false_without_settlement_and_takes_no_builds() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory);
    let started = (SystemTime::now(), Instant::now());
    let ended = (Instant::now(), SystemTime::now());
    store.open_listing_draft("py:a", started, ended, vec![], (&[], Default::default()), &|| unreachable!(), || unreachable!()).unwrap();
    assert!(!store.has_listing_draft("py:a"));
}
