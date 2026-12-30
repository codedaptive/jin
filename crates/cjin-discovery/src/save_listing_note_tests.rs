use crate::listing::LISTING;
use crate::save_listing_note::save_listing_note;
use crate::MissingStore;
use cjin_store::{Deadline, History};
use std::time::Duration;
use store_memory::Memory;

type Fields = Option<(String, String)>;

fn supplied() -> Fields {
    Some(("roles".into(), "free".into()))
}

#[test]
fn returns_the_callers_latched_store_error() {
    let store = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    let missing = MissingStore::new(&store);
    missing.findings().unwrap();
    let error = missing.said().unwrap();
    let result = save_listing_note::<String>(&missing, |_| None, "py:a", Some("failed"), None, |_| Ok(None));
    assert_eq!(result, Err(error));
}

#[test]
fn writes_one_note_in_the_listing_field_order() {
    let none: Fields = None;
    for (hash, why, key, fields, asked_root, message) in [
        (Some("hash"), None, None, supplied(), Some(Some("a")), "py:a\thash\t\troles\tfree"),
        (Some("hash"), None, None, none.clone(), Some(Some("a")), "py:a\thash\t"),
        (Some("hash"), None, Some("key"), none.clone(), Some(Some("a")), "py:a\thash\t\t\t\tkey"),
        (Some("hash"), None, Some("key"), supplied(), Some(Some("a")), "py:a\thash\t\troles\tfree\tkey"),
        (Some("hash"), Some("a\tb\nc"), Some("key"), supplied(), None, "py:a\thash\ta b c\t\t\tkey"),
        (Some("hash"), Some("failed"), None, supplied(), None, "py:a\thash\tfailed"),
        (Some("unreadable:1"), None, None, supplied(), Some(None), "py:a\tunreadable:none\t\troles\tfree"),
        (Some("unchecked"), None, None, none.clone(), Some(None), "py:a\tunreadable:none\t"),
        (None, Some("failed"), None, none.clone(), None, "py:a\tunreadable:none\tfailed"),
    ] {
        let store = Memory::default();
        let mut asked = None;
        let code_hash = |root: &str| {
            assert_eq!(root, "a");
            hash.map(str::to_owned)
        };
        save_listing_note(&MissingStore::new(&store), code_hash, "py:a", why, key, |root| {
            asked = Some(root.map(str::to_owned));
            Ok::<Fields, String>(fields)
        })
        .unwrap();
        assert_eq!(store.findings().unwrap(), vec![(LISTING.to_owned(), message.to_owned())], "{message:?}");
        assert_eq!(asked, asked_root.map(|root| root.map(str::to_owned)), "{message:?}");
    }
}

#[test]
fn saves_nothing_without_a_path_or_when_the_fields_fail() {
    for (source, expected) in [("rs:", Ok(())), ("py:a", Err("4:fields".to_owned()))] {
        let store = Memory::default();
        let result = save_listing_note(&MissingStore::new(&store), |_| Some("hash".into()), source, None, None, |_| {
            Err::<Fields, String>("4:fields".into())
        });
        assert_eq!(result, expected, "{source}");
        assert!(store.findings().unwrap().is_empty(), "{source}");
    }
}

#[test]
fn a_note_replaces_only_the_note_of_the_same_identity() {
    for (label, first, second, kept) in [
        ("readable clean", ("h1", None, None), ("h2", None, None), 1),
        ("unreadable clean beside readable", ("h1", None, None), ("unreadable:1", None, None), 2),
        ("unreadable clean", ("unreadable:1", None, None), ("unchecked", None, None), 1),
        ("failure beside clean", ("h1", None, Some("k")), ("h1", Some("failed"), Some("k")), 2),
        ("same failed key", ("h1", Some("one"), Some("k")), ("h2", Some("two"), Some("k")), 1),
        ("other failed key", ("h1", Some("one"), Some("k")), ("h1", Some("one"), Some("l")), 2),
        ("unkeyed failure, same code", ("h1", Some("one"), None), ("h1", Some("two"), None), 1),
        ("unkeyed failure, other code", ("h1", Some("one"), None), ("h2", Some("one"), None), 2),
    ] {
        let store = Memory::default();
        let missing = MissingStore::new(&store);
        for (hash, why, key) in [first, second] {
            save_listing_note::<String>(&missing, |_| Some(hash.into()), "py:a", why, key, |_| Ok(None)).unwrap();
        }
        assert_eq!(store.findings().unwrap().len(), kept, "{label}");
    }
}
