use super::folder_listing::folder_listing;
use checks::EntryKind::{File, Folder, Link};
use checks::{EntryKind, FolderEntry};

/// A path, and the answer kind_of gives for it.
type Item = (&'static str, Result<EntryKind, String>);
/// The listing, or kind_of's error.
type Listing = Result<Vec<FolderEntry>, String>;

fn entry(name: &str, kind: EntryKind) -> FolderEntry {
    FolderEntry { name: name.to_string(), kind }
}

fn err(why: &str) -> Result<EntryKind, String> {
    Err(why.to_string())
}

#[test]
fn folder_listing_lists_each_direct_name_once() {
    // Each item carries the answer kind_of gives for it, so an `Err` item that is never asked cannot fail the row.
    let rows: [(&str, Vec<Item>, Listing); 6] = [
        (
            ".",
            vec![("Cargo.toml", Ok(File)), ("core/Cargo.toml", Ok(File)), ("core/src/lib.rs", Ok(File)), ("ln", Ok(Link))],
            Ok(vec![entry("Cargo.toml", File), entry("core", Folder), entry("ln", Link)]),
        ),
        (
            "core",
            vec![("Cargo.toml", Ok(File)), ("core/Cargo.toml", Ok(File)), ("core/src/lib.rs", Ok(File)), ("corex/a", Ok(File))],
            Ok(vec![entry("Cargo.toml", File), entry("src", Folder)]),
        ),
        (".", vec![("a/b", err("a deeper path is not asked"))], Ok(vec![entry("a", Folder)])),
        (".", vec![("a/b", Ok(File)), ("a", err("a name seen already is not asked"))], Ok(vec![entry("a", Folder)])),
        ("sub", vec![("sub", Ok(Folder))], Ok(vec![])),
        (".", vec![("ok", Ok(File)), ("gone", err("gone cannot be read"))], Err("gone cannot be read".to_string())),
    ];
    for (folder, items, want) in rows {
        let got = folder_listing(items.clone(), folder, &|kind| kind);
        assert_eq!(got, want, "folder {folder:?}, items {items:?}");
    }
}
