use super::folder_listing::folder_listing;
use checks::EntryKind::{File, Folder, Link};
use checks::{EntryKind, FolderEntry};

type Item = (&'static str, Result<EntryKind, String>);
type Listing = Result<Vec<FolderEntry>, String>;

#[test]
fn folder_listing_lists_each_direct_name_once() {
    let entry = |name: &str, kind| FolderEntry { name: name.into(), kind };
    let rows: [(&str, &str, Vec<Item>, Listing); 6] = [
        (
            "top-level entries in first-seen order",
            ".",
            vec![
                ("Cargo.toml", Ok(File)),
                ("core/Cargo.toml", Ok(File)),
                ("core/src/lib.rs", Ok(File)),
                ("ln", Ok(Link)),
            ],
            Ok(vec![entry("Cargo.toml", File), entry("core", Folder), entry("ln", Link)]),
        ),
        (
            "bounded folder prefix",
            "core",
            vec![
                ("Cargo.toml", Ok(File)),
                ("core/Cargo.toml", Ok(File)),
                ("core/src/lib.rs", Ok(File)),
                ("corex/a", Ok(File)),
            ],
            Ok(vec![entry("Cargo.toml", File), entry("src", Folder)]),
        ),
        (
            "deeper path is not asked",
            ".",
            vec![("a/b", Err("a deeper path is not asked".into()))],
            Ok(vec![entry("a", Folder)]),
        ),
        (
            "seen name is not asked again",
            ".",
            vec![("a/b", Ok(File)), ("a", Err("a name seen already is not asked".into()))],
            Ok(vec![entry("a", Folder)]),
        ),
        ("submodule lists empty", "sub", vec![("sub", Ok(Folder))], Ok(vec![])),
        (
            "direct entry error",
            ".",
            vec![("ok", Ok(File)), ("gone", Err("gone cannot be read".into()))],
            Err("gone cannot be read".into()),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, folder, items, want)| {
            let got = folder_listing(items, folder, &|kind| kind);
            (got != want).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
