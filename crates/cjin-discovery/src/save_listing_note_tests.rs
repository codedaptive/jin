use crate::draft_inventory::DraftInventory;
use crate::draft_outcome::DraftOutcome;
use crate::save_listing_note::save_listing_note;
use crate::MissingStore;
use cjin_rows::{Row, WT};
use cjin_runner::BuildRecords;
use cjin_store::{BuildReads, CallKind, CallStart, Deadline, History, Inventories, RunSettlement, LISTING_NOTE_KIND};
use std::time::{Duration, Instant, SystemTime};
use store_memory::Memory;

type Fields = Option<(String, String)>;

fn supplied() -> Fields {
    Some(("roles".into(), "free".into()))
}

#[test]
fn leaves_the_callers_latched_store_error_to_the_caller() {
    let store = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
    let missing = MissingStore::new(&store);
    missing.findings().unwrap();
    let error = missing.said().unwrap();
    let result = save_listing_note::<String>(&missing, |_| None, "py:a", Some("failed"), None, |_| Ok(None));
    assert_eq!((result, missing.said()), (Ok(()), Some(error)));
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
        assert_eq!(store.findings().unwrap(), vec![(LISTING_NOTE_KIND.to_owned(), message.to_owned())], "{message:?}");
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

fn start_call(memory: &Memory) {
    memory.start_call(&CallStart { pid: 123, started_ms: 1000, folder: "/repo".into(), commit: None, kind: CallKind::Prove }).unwrap();
}

#[test]
fn saves_the_note_directly_in_table_mode_without_a_draft() {
    let memory = Memory::default();
    start_call(&memory);
    let store = MissingStore::new(&memory).with_settlement(&memory);
    save_listing_note::<String>(&store, |_| Some("hash".into()), "py:a", None, None, |_| Ok(supplied())).unwrap();
    let note = (LISTING_NOTE_KIND.to_owned(), "py:a\thash\t\troles\tfree".to_owned());
    assert_eq!(memory.findings().unwrap(), vec![note.clone()]);
    memory.settle_call().unwrap();
    assert_eq!(memory.findings().unwrap(), vec![note]);
}

#[test]
fn a_draft_without_an_inventory_keeps_the_note_roles() {
    let memory = Memory::default();
    start_call(&memory);
    let store = MissingStore::new(&memory).with_settlement(&memory);
    let started = (SystemTime::now(), Instant::now());
    let ended = (Instant::now(), SystemTime::now());
    let listed = (&[][..], Default::default());
    store.open_listing_draft("py:a", started, ended, vec![], listed, &|| None, || BuildRecords { reads: vec![], writes: vec![] }).unwrap();
    save_listing_note::<String>(&store, |_| Some("hash".into()), "py:a", None, None, |_| Ok(supplied())).unwrap();
    assert!(memory.findings().unwrap().is_empty());
    memory.settle_call().unwrap();
    assert!(memory.inventories_of("py:a").unwrap().is_empty());
    let note = (LISTING_NOTE_KIND.to_owned(), "py:a\thash\t\troles\tfree".to_owned());
    assert_eq!(memory.findings().unwrap(), vec![note]);
}

#[test]
fn a_draft_with_unreadable_state_stages_only_the_note() {
    for (label, hash, fields, expected, asks, message) in [
        ("unreadable success", "unreadable:1", Ok(supplied()), Ok(()), true, "py:a\tunreadable:none\t\troles\tfree"),
        ("fields error", "hash", Err("4:fields".to_owned()), Err("4:fields".to_owned()), true, "py:a\tunreadable:none\t"),
    ] {
        let memory = Memory::default();
        start_call(&memory);
        let store = MissingStore::new(&memory).with_settlement(&memory);
        let started = (SystemTime::now(), Instant::now());
        let ended = (Instant::now(), SystemTime::now());
        store.open_listing_draft("py:a", started, ended, vec![], (&[], Default::default()), &|| None, || BuildRecords {
            reads: vec![("unit".into(), "artifact".into(), vec![Row::new(WT, "a/build-input", "v2")])],
            writes: vec![("unit".into(), vec!["target/bin".into()])],
        }).unwrap();
        assert!(store.draft_listing_inventory("py:a", || DraftInventory {
            key: "key".into(),
            rows: vec![Row::new(WT, "a/input", "v1")],
            outcome: DraftOutcome::Listed { tests: vec![], ignored: vec![], test_files: vec![] },
        }));
        let mut asked = false;
        let result = save_listing_note::<String>(&store, |_| Some(hash.into()), "py:a", None, Some("key"), |_| {
            asked = true;
            fields
        });
        assert_eq!(result, expected, "{label}");
        assert!(memory.findings().unwrap().is_empty(), "{label}");
        memory.settle_call().unwrap();
        assert!(memory.inventories_of("py:a").unwrap().is_empty(), "{label}");
        assert_eq!(memory.build_reads("unit", "artifact").unwrap(), None, "{label}");
        assert_eq!(memory.build_writes("unit").unwrap(), None, "{label}");
        let note = (LISTING_NOTE_KIND.to_owned(), message.to_owned());
        assert_eq!(memory.findings().unwrap(), vec![note], "{label}");
        assert_eq!(asked, asks, "{label}");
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
