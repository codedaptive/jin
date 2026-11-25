use ccvcslib::{RevisionEntry, RevisionEntryKind};

use super::content_from_tree;
use crate::entries::EntriesError;
use crate::EntryContent;

const OID: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

fn entry(kind: RevisionEntryKind) -> RevisionEntry {
    RevisionEntry::new(kind, OID, "p")
}

#[test]
fn a_regular_file_is_not_executable() {
    assert_eq!(
        content_from_tree(&entry(RevisionEntryKind::File), Some(b"x\n".to_vec())),
        Ok(EntryContent::File { executable: false, bytes: b"x\n".to_vec() })
    );
}

#[test]
fn an_executable_file_is_executable() {
    assert_eq!(
        content_from_tree(&entry(RevisionEntryKind::ExecutableFile), Some(b"#!/bin/sh\n".to_vec())),
        Ok(EntryContent::File { executable: true, bytes: b"#!/bin/sh\n".to_vec() })
    );
}

#[test]
fn a_link_is_its_target() {
    assert_eq!(
        content_from_tree(&entry(RevisionEntryKind::Link), Some(b"../other/target".to_vec())),
        Ok(EntryContent::Link { target: "../other/target".into() })
    );
}

#[test]
fn a_link_target_that_is_not_utf8_is_not_utf8_path() {
    assert_eq!(
        content_from_tree(&entry(RevisionEntryKind::Link), Some(b"t\xff".to_vec())),
        Err(EntriesError::NotUtf8Path("t\u{fffd}".into()))
    );
}

#[test]
fn a_gitlink_is_a_submodule_at_its_commit_with_nothing_uncommitted() {
    assert_eq!(
        content_from_tree(&entry(RevisionEntryKind::NestedRepository), None),
        Ok(EntryContent::Submodule { commit: OID.into(), uncommitted: Vec::new() })
    );
}

#[test]
fn a_blob_kind_without_its_blob_is_bad_output() {
    for kind in [RevisionEntryKind::File, RevisionEntryKind::ExecutableFile, RevisionEntryKind::Link] {
        assert!(matches!(content_from_tree(&entry(kind), None), Err(EntriesError::BadOutput(_))), "{kind:?}");
    }
}
