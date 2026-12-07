use checks::{EntryKind, FolderEntry, RepoReader};
use receipts::{CoverEntry, EntryContent};

use super::entries_reader::EntriesReader;

fn tree() -> Vec<CoverEntry> {
    let file = |path: &str, bytes: &[u8]| CoverEntry {
        path: path.into(),
        content: EntryContent::file(false, bytes.to_vec()),
    };
    vec![
        file("Cargo.toml", b"top"),
        CoverEntry { path: "latest".into(), content: EntryContent::Link { target: "src".into() } },
        file("src/lib.rs", b"lib"),
        file("src/deep/a.rs", b"a"),
        file("srcx/b.rs", b"b"),
        CoverEntry { path: "vendor".into(), content: EntryContent::Submodule { commit: "c0".into(), uncommitted: vec![] } },
    ]
}

#[test]
fn read_file_gives_a_file_entry_bytes_and_names_the_path_otherwise() {
    let mut entries = tree();
    let with_id = |path: &str, bytes: &[u8], id: &str| CoverEntry {
        path: path.into(),
        content: EntryContent::file_with_id(false, bytes.to_vec(), id.into()),
    };
    entries.extend([
        with_id("held.rs", b"h", "1d"),
        with_id("id_only.rs", b"", "2e"),
        with_id("empty.rs", b"", "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"),
        with_id("empty256.rs", b"", "473a0f4c3be8a93681a267e3b1e9a7dcda1185436fe141f7749120a303721813"),
        with_id("held_empty_id.rs", b"x", "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"),
        with_id("twice.rs", b"first", "3f"),
        with_id("twice.rs", b"second", "4a"),
    ]);
    let reader = EntriesReader::new(&entries);
    let rows: [(&str, Result<Vec<u8>, String>); 12] = [
        ("Cargo.toml", Ok(b"top".to_vec())),
        ("held.rs", Ok(b"h".to_vec())),
        (
            "id_only.rs",
            Err("the folder read holds only its git id, and this reader has no repository folder to read it from".into()),
        ),
        ("empty.rs", Ok(Vec::new())),
        ("empty256.rs", Ok(Vec::new())),
        ("held_empty_id.rs", Ok(b"x".to_vec())),
        ("twice.rs", Ok(b"first".to_vec())),
        ("src/deep/a.rs", Ok(b"a".to_vec())),
        ("latest", Err("latest is not a file".into())),
        ("vendor", Err("vendor is not a file".into())),
        ("src", Err("no file at src".into())),
        ("src/missing.rs", Err("no file at src/missing.rs".into())),
    ];
    let failures: Vec<&str> =
        rows.iter().filter(|(path, want)| reader.read_file(path) != *want).map(|(path, _)| *path).collect();
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn list_folder_gives_each_direct_child_once_by_kind() {
    let entries = tree();
    let reader = EntriesReader::new(&entries);
    let entry = |name: &str, kind| FolderEntry { name: name.into(), kind };
    let rows = [
        (
            ".",
            vec![
                entry("Cargo.toml", EntryKind::File),
                entry("latest", EntryKind::Link),
                entry("src", EntryKind::Folder),
                entry("srcx", EntryKind::Folder),
                entry("vendor", EntryKind::Folder),
            ],
        ),
        ("src", vec![entry("deep", EntryKind::Folder), entry("lib.rs", EntryKind::File)]),
        ("src/deep", vec![entry("a.rs", EntryKind::File)]),
        ("vendor", vec![]),
        ("nothing", vec![]),
    ];
    // The contract leaves the order open, so each listing is compared sorted by name.
    let sorted = |folder: &str| {
        reader.list_folder(folder).map(|mut listed| {
            listed.sort_by(|a, b| a.name.cmp(&b.name));
            listed
        })
    };
    let failures: Vec<&str> = rows
        .iter()
        .filter(|(folder, want)| sorted(folder).as_ref() != Ok(want))
        .map(|(folder, _)| *folder)
        .collect();
    assert!(failures.is_empty(), "{failures:?}");
}
