use std::collections::BTreeMap;

use ccvcslib::{RevisionEntry, RevisionEntryKind};
use tempfile::tempdir;

use super::tree_contents;
use crate::test_repo::repo_with;
use crate::{CoverEntry, EntryContent};

const HELLO: &str = "ce013625030ba8dba906f756967f9e9ca394464a";
const SUB: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

fn entry(kind: RevisionEntryKind, id: &str, path: &str) -> RevisionEntry {
    RevisionEntry::new(kind, id, path)
}

#[test]
fn files_get_their_blobs_and_gitlinks_their_commit_in_tree_order() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("h.txt", "hello\n")]);
    let tree = vec![
        entry(RevisionEntryKind::ExecutableFile, HELLO, "bin/h"),
        entry(RevisionEntryKind::NestedRepository, SUB, "sub"),
        entry(RevisionEntryKind::File, HELLO, "h.txt"),
    ];
    assert_eq!(
        tree_contents(dir.path(), &tree, BTreeMap::new()).unwrap(),
        vec![
            CoverEntry { path: "bin/h".into(), content: EntryContent::File { executable: true, bytes: b"hello\n".to_vec() } },
            CoverEntry { path: "sub".into(), content: EntryContent::Submodule { commit: SUB.into(), uncommitted: Vec::new() } },
            CoverEntry { path: "h.txt".into(), content: EntryContent::File { executable: false, bytes: b"hello\n".to_vec() } },
        ]
    );
}

#[test]
fn an_empty_tree_is_no_entries() {
    let dir = tempdir().unwrap();
    assert_eq!(tree_contents(dir.path(), &[], BTreeMap::new()).unwrap(), Vec::<CoverEntry>::new());
}
