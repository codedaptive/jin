use crate::kept_listing::KeptListing;
use crate::kept_listings::{kept_listings, parse};
use cjin_cases::FileRoles;
use cjin_rows::{Row, WT};
use cjin_store::{History, Inventories, LISTING_NOTE_KIND};
use store_memory::Memory;

#[test]
fn keeps_listing_notes_in_store_order_and_blanks_unusable_ones() {
    let store = Memory::default();
    for (kind, source, message) in [
        (LISTING_NOTE_KIND,"py:z", "py:z\tz-code\t"),
        (LISTING_NOTE_KIND,"py:a", "py:a\ta-code\tcollection failed"),
        (LISTING_NOTE_KIND,"py:b", "py:b\tunchecked\t"),
        (LISTING_NOTE_KIND,"py:c", "py:c\tunreadable:1\tfault"),
        (LISTING_NOTE_KIND,"py:d", "py:d\tmissing reason"),
        (LISTING_NOTE_KIND,"py:f", "py:f\tunreadable:none\tfault"),
        (LISTING_NOTE_KIND,"rs:", "rs:\tcode\told top"),
        (LISTING_NOTE_KIND,"rs:.", "rs:.\tcode\twritten top"),
        ("other", "py:e", "py:e\tcode\tother finding"),
    ] {
        store.save_feedback(kind, &[source.into()], message).unwrap();
    }
    let notes = kept_listings(&store).unwrap();
    assert!(notes.iter().all(|note| note.roles.is_none() && note.free.is_none() && note.key.is_none()));
    assert_eq!(
        notes.iter().map(|note| (note.source.as_str(), note.code.as_str(), note.why.as_str())).collect::<Vec<_>>(),
        vec![
            ("py:z", "z-code", ""),
            ("py:a", "a-code", "collection failed"),
            ("py:b", "unchecked", ""),
            ("py:c", "unchecked", "fault"),
            ("py:d", "unchecked", ""),
            ("py:f", "unreadable:none", "fault"),
            ("rs:.", "code", "written top"),
        ]
    );
}

#[test]
fn keyed_listing_notes_require_the_sources_inventory() {
    for (label, inventory, why, usable) in [
        ("missing inventory", None, "", false),
        ("different key", Some(("py:a", "other", None)), "", false),
        ("different source", Some(("py:b", "key", None)), "", false),
        ("failed inventory", Some(("py:a", "key", Some("1:failed"))), "", false),
        ("matching inventory", Some(("py:a", "key", None)), "", true),
        ("uncollected", None, "uncollected file", true),
    ] {
        let store = Memory::default();
        match inventory {
            Some((source, key, Some(failure))) => {
                store.save_failed_inventory(source, key, &[Row::new(WT, "a/x.py", "1")], failure).unwrap();
            }
            Some((source, key, None)) => store.save_inventory_needing(source, key, &[], &[], &[], None, &[]).unwrap(),
            None => {}
        }
        store.save_feedback(LISTING_NOTE_KIND,&["py:a".into()], &format!("py:a\tcode\t{why}\t{{}}\tfree\tkey")).unwrap();
        let notes = kept_listings(&store).unwrap();
        assert_eq!(notes.len(), 1, "{label}");
        let note = &notes[0];
        assert_eq!(note.code, if usable { "code" } else { "unchecked" }, "{label}");
        assert_eq!(note.why, why, "{label}");
        assert_eq!(note.roles, usable.then(FileRoles::default), "{label}");
        assert_eq!(note.free.as_deref(), usable.then_some("free"), "{label}");
        assert_eq!(note.key.as_deref(), usable.then_some("key"), "{label}");
    }
}

#[test]
fn parse_reads_a_note_without_looking_for_its_inventory() {
    let kept = KeptListing {
        source: "py:a".into(), code: "code".into(), why: String::new(), roles: Some(FileRoles::default()),
        free: Some("free".into()), key: Some("key".into()),
    };
    for (message, expected) in [("py:a\tcode\t\t{}\tfree\tkey", Some(kept)), ("rs:\tcode\t", None)] {
        assert_eq!(parse(message), expected, "{message:?}");
    }
}
