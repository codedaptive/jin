// codechi:test zut
use crate::kept_listings::kept_listings;
use crate::listing::{remember_listing, LISTING};
use cjin_repo::FileStates;
use cjin_store::History;
use store_memory::Memory;

#[test]
fn keeps_comparable_listing_notes_in_store_order() {
    let store = Memory::default();
    for (source, why) in [("py:z", None), ("py:a", Some("collection failed"))] {
        remember_listing(&store, &FileStates::default(), source, why).unwrap();
    }
    for (kind, source, message) in [
        (LISTING, "py:b", "py:b\tunchecked\t"),
        (LISTING, "py:c", "py:c\tunreadable:1\tfault"),
        (LISTING, "py:d", "py:d\tmissing reason"),
        (LISTING, "rs:", "rs:\tcode\told top"),
        (LISTING, "rs:.", "rs:.\tcode\twritten top"),
        ("other", "py:e", "py:e\tcode\tother finding"),
    ] {
        store.save_feedback(kind, &[source.into()], message).unwrap();
    }
    let empty_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert_eq!(kept_listings(&store).unwrap(), vec![
        ("py:z".to_owned(), empty_hash.to_owned(), String::new()),
        ("py:a".to_owned(), empty_hash.to_owned(), "collection failed".to_owned()),
        ("rs:.".to_owned(), "code".to_owned(), "written top".to_owned()),
    ]);
}
