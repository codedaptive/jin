use crate::{MissingStore, StagedListing};
use cjin_rows::{Row, WT};
use std::time::{Instant, SystemTime};
use store_memory::Memory;

#[test]
fn take_staged_listings_hands_over_each_listing_once() {
    let memory = Memory::default();
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let started = (SystemTime::now(), Instant::now());
    let listings: Vec<_> = [("one", "cargo:a"), ("two", "py:b")].into_iter().map(|(id, source)| StagedListing {
        id: id.into(), source: source.into(), started, reads: vec![Row::new(WT, source, "v1")],
        evidence: Default::default(), unwatched_link: None,
    }).collect();
    store.staged.lock().unwrap().extend(listings.clone());
    assert_eq!(store.take_staged_listings(), listings);
    assert!(store.take_staged_listings().is_empty());
}
