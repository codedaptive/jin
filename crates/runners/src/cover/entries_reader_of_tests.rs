use std::collections::BTreeSet;
use std::path::PathBuf;

use checks::{EntryKind, FolderEntry, RepoReader};
use receipts::{CoverEntry, EntryContent};

use super::entries_reader::EntriesReader;
use super::folder_read::FolderRead;

#[test]
fn of_reads_the_entries_of_the_read() {
    let file =
        |path: &str, bytes: &[u8]| CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) };
    let read = FolderRead {
        entries: vec![file("Cargo.toml", b"top"), file("src/lib.rs", b"lib")],
        tracked: BTreeSet::new(),
        root: PathBuf::from("/repo"),
        left_out: BTreeSet::new(),
    };
    let reader = EntriesReader::of(&read);
    let rows: [(&str, Result<Vec<u8>, String>); 3] = [
        ("Cargo.toml", Ok(b"top".to_vec())),
        ("src/lib.rs", Ok(b"lib".to_vec())),
        ("absent.rs", Err("no file at absent.rs".into())),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(path, want)| {
            let got = reader.read_file(path);
            (got != want).then(|| format!("{path}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    // The contract leaves the order open, so the listing is compared sorted by name.
    let mut listed = reader.list_folder(".").unwrap();
    listed.sort_by(|a, b| a.name.cmp(&b.name));
    assert_eq!(
        listed,
        vec![
            FolderEntry { name: "Cargo.toml".into(), kind: EntryKind::File },
            FolderEntry { name: "src".into(), kind: EntryKind::Folder },
        ]
    );
}
