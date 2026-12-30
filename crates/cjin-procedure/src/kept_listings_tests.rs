// codechi:test zut
use crate::remember_listing;
use cjin_discovery::kept_listings;
use cjin_repo::FileStates;
use cjin_store::{History, Inventories, LISTING_NOTE_KIND};
use store_memory::Memory;

#[test]
fn keeps_comparable_listing_notes_in_store_order() {
    let store = Memory::default();
    for (source, why) in [("py:z", None), ("py:a", Some("collection failed"))] {
        remember_listing(&store, &FileStates::default(), source, why).unwrap();
    }
    for (kind, source, message) in [
        (LISTING_NOTE_KIND, "py:b", "py:b\tunchecked\t"),
        (LISTING_NOTE_KIND, "py:c", "py:c\tunreadable:1\tfault"),
        (LISTING_NOTE_KIND, "py:d", "py:d\tmissing reason"),
        (LISTING_NOTE_KIND, "rs:", "rs:\tcode\told top"),
        (LISTING_NOTE_KIND, "rs:.", "rs:.\tcode\twritten top"),
        ("other", "py:e", "py:e\tcode\tother finding"),
    ] {
        store.save_feedback(kind, &[source.into()], message).unwrap();
    }
    let empty_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let notes = kept_listings(&store).unwrap();
    assert!(notes.iter().all(|note| note.roles.is_none() && note.free.is_none() && note.key.is_none()));
    assert_eq!(notes.iter().map(|note| note.source.as_str()).collect::<Vec<_>>(),
        vec!["py:z", "py:a", "py:b", "py:c", "py:d", "rs:."]);
    assert_eq!((&notes[0].code, &notes[0].why), (&empty_hash.to_owned(), &String::new()));
    assert_eq!((&notes[1].code, &notes[1].why), (&empty_hash.to_owned(), &"collection failed".to_owned()));
    assert_eq!((&notes[5].code, &notes[5].why), (&"code".to_owned(), &"written top".to_owned()));
}

#[test]
fn keyed_listing_notes_require_the_sources_inventory() {
    for (label, inventory, why, has_roles) in [
        ("missing inventory", None, "", false),
        ("different key", Some(("py:a", "other")), "", false),
        ("different source", Some(("py:b", "key")), "", false),
        ("matching inventory", Some(("py:a", "key")), "", true),
        ("uncollected", None, "uncollected file", true),
    ] {
        let store = Memory::default();
        if let Some((source, key)) = inventory {
            store.save_inventory_needing(source, key, &[], &[], &[], None, &[]).unwrap();
        }
        let code = FileStates::default().code_hash(&["a".into()]);
        store.save_feedback(LISTING_NOTE_KIND, &["py:a".into()], &format!("py:a\t{code}\t{why}\t{{}}\t{code}\tkey")).unwrap();
        let notes = kept_listings(&store).unwrap();
        assert_eq!(notes.len(), 1, "{label}");
        assert_eq!(notes[0].roles, has_roles.then(cjin_cases::FileRoles::default), "{label}");
        if !has_roles {
            let answer = crate::answering_note::answering_note(&notes, &crate::declaration_free_code_tests::Blobs::default(),
                std::path::Path::new("/missing-worktree"), &FileStates::default(), "py:a").unwrap();
            assert_eq!(answer, None, "{label}");
        }
    }
}
