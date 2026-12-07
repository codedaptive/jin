use std::cell::RefCell;
use std::collections::BTreeMap;

use checks::{EntryKind, FolderEntry, RepoReader};
use receipts::{CoverEntry, EntryContent};

use super::entries_reader::EntriesReader;
use super::holding_reader::HoldingReader;

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

#[test]
fn holding_reader_gives_held_bytes_and_lists_the_inner_folder() {
    let before = [file("app/Cargo.toml", b"before")];
    let after = [file("app/Cargo.toml", b"after"), file("app/new.rs", b"new"), file("build.rs", b"b")];
    let held = RefCell::new(BTreeMap::new());
    let first_read = HoldingReader { inner: &EntriesReader::new(&before), held: &held }.read_file("app/Cargo.toml");
    let held_after_first = held.borrow().get("app/Cargo.toml").cloned();
    let later = EntriesReader::new(&after);
    let reader = HoldingReader { inner: &later, held: &held };
    let mut top = reader.list_folder(".").unwrap_or_default();
    top.sort_by(|a, b| a.name.cmp(&b.name));
    let rows: [(&str, bool); 5] = [
        ("the first read gives the first reader's bytes", first_read == Ok(b"before".to_vec())),
        ("a read through the first reader is held", held_after_first == Some(b"before".to_vec())),
        ("a held path gives the held bytes", reader.read_file("app/Cargo.toml") == Ok(b"before".to_vec())),
        ("a path not held reads from the later reader", reader.read_file("app/new.rs") == Ok(b"new".to_vec())),
        (
            "the folder lists from the later reader",
            top == [
                FolderEntry { name: "app".into(), kind: EntryKind::Folder },
                FolderEntry { name: "build.rs".into(), kind: EntryKind::File },
            ],
        ),
    ];
    let failures: Vec<&str> = rows.iter().filter(|(_, ok)| !ok).map(|(name, _)| *name).collect();
    assert!(failures.is_empty(), "{failures:?}");
}
