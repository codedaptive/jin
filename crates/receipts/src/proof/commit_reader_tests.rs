use std::path::Path;

use ccvcslib::RevisionEntry;
use checks::{EntryKind, FolderEntry, RepoReader};

use super::CommitReader;

fn entry(mode: &str, path: &str) -> RevisionEntry {
    RevisionEntry { mode: mode.into(), id: "0123456789abcdef0123456789abcdef01234567".into(), path: path.into() }
}

fn listed(name: &str, kind: EntryKind) -> FolderEntry {
    FolderEntry { name: name.into(), kind }
}

#[test]
fn list_folder_lists_what_is_directly_in_the_folder() {
    let tree = vec![
        entry("100644", "README"),
        entry("120000", "latest"),
        entry("100644", "src/lib.rs"),
        entry("100755", "src/bin/run"),
        entry("100644", "src/bin/other"),
        entry("160000", "vendor"),
    ];
    let reader = CommitReader { repo: Path::new("unused"), tree: &tree };
    let rows: [(&str, Vec<FolderEntry>); 5] = [
        (
            ".",
            vec![
                listed("README", EntryKind::File),
                listed("latest", EntryKind::Link),
                listed("src", EntryKind::Folder),
                listed("vendor", EntryKind::Folder),
            ],
        ),
        ("src", vec![listed("bin", EntryKind::Folder), listed("lib.rs", EntryKind::File)]),
        ("src/bin", vec![listed("other", EntryKind::File), listed("run", EntryKind::File)]),
        ("vendor", vec![]),
        ("missing", vec![]),
    ];
    for (folder, expected) in rows {
        let mut got = reader.list_folder(folder).expect("listing never fails");
        got.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(got, expected, "folder {folder}");
    }
}
