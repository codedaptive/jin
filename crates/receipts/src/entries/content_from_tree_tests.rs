use ccvcslib::RevisionEntry;

use super::content_from_tree;
use crate::entries::EntriesError;
use crate::EntryContent;

const OID: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

fn entry(mode: &str) -> RevisionEntry {
    RevisionEntry { mode: mode.into(), id: OID.into(), path: "p".into() }
}

#[test]
fn a_regular_file_is_not_executable() {
    assert_eq!(
        content_from_tree(&entry("100644"), Some(b"x\n".to_vec())),
        Ok(EntryContent::File { executable: false, bytes: b"x\n".to_vec() })
    );
}

#[test]
fn an_executable_file_is_executable() {
    assert_eq!(
        content_from_tree(&entry("100755"), Some(b"#!/bin/sh\n".to_vec())),
        Ok(EntryContent::File { executable: true, bytes: b"#!/bin/sh\n".to_vec() })
    );
}

#[test]
fn a_link_is_its_target() {
    assert_eq!(
        content_from_tree(&entry("120000"), Some(b"../other/target".to_vec())),
        Ok(EntryContent::Link { target: "../other/target".into() })
    );
}

#[test]
fn a_link_target_that_is_not_utf8_is_not_utf8_path() {
    assert_eq!(
        content_from_tree(&entry("120000"), Some(b"t\xff".to_vec())),
        Err(EntriesError::NotUtf8Path("t\u{fffd}".into()))
    );
}

#[test]
fn a_gitlink_is_a_submodule_at_its_commit_with_nothing_uncommitted() {
    assert_eq!(
        content_from_tree(&entry("160000"), None),
        Ok(EntryContent::Submodule { commit: OID.into(), uncommitted: Vec::new() })
    );
}

#[test]
fn a_blob_kind_without_its_blob_is_bad_output() {
    for mode in ["100644", "100755", "120000"] {
        assert!(matches!(content_from_tree(&entry(mode), None), Err(EntriesError::BadOutput(_))), "{mode}");
    }
}

#[test]
fn another_mode_is_bad_output() {
    for mode in ["040000", "100664", ""] {
        assert!(matches!(content_from_tree(&entry(mode), Some(Vec::new())), Err(EntriesError::BadOutput(_))), "{mode}");
    }
}
