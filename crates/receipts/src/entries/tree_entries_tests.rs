use std::collections::BTreeMap;

use ccvcslib::{RevisionEntry, RevisionEntryKind};
use tempfile::tempdir;

use super::tree_entries;
use crate::test_repo::repo_with;
use crate::{CoverEntry, EntryContent};

/// The blob id of "hello\n", which `repo_with` stores for `h.txt`.
const HELLO: &str = "ce013625030ba8dba906f756967f9e9ca394464a";
const SUB: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

fn entry(kind: RevisionEntryKind, path: &str) -> RevisionEntry {
    let id = if kind == RevisionEntryKind::NestedRepository { SUB } else { HELLO };
    RevisionEntry::new(kind, id, path)
}

fn hello(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: b"hello\n".to_vec() } }
}

#[test]
fn wanted_paths_less_the_never_covered_sorted_by_path() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("h.txt", "hello\n")]);
    let tree = [
        entry(RevisionEntryKind::File, "src/z.txt"),
        entry(RevisionEntryKind::File, "other/o.txt"),
        entry(RevisionEntryKind::NestedRepository, "src/sub"),
        entry(RevisionEntryKind::File, "src/jin.toml"),
        entry(RevisionEntryKind::File, "src/a.txt"),
    ];
    assert_eq!(
        tree_entries(dir.path(), &tree, |path| path.starts_with("src/"), BTreeMap::new()).unwrap(),
        vec![
            hello("src/a.txt"),
            CoverEntry { path: "src/sub".into(), content: EntryContent::Submodule { commit: SUB.into(), uncommitted: Vec::new() } },
            hello("src/z.txt"),
        ]
    );
}
