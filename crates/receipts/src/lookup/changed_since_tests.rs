use crate::cover::{file_digests, CoverEntry, CoverRules, EntryContent};
use crate::receipt::{Receipt, Verdict};

use super::changed_since;
use super::fixture_receipt;
use super::{ChangeKind, FileChange};

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: bytes.to_vec() } }
}

/// A receipt whose record of the covered files is that of `entries` under `rules`.
fn receipt_of(entries: &[CoverEntry], rules: &CoverRules) -> Receipt {
    let mut made = fixture_receipt("a1", "linux-x86_64", 10, Verdict::Proven);
    made.code.files = file_digests(entries, rules);
    made
}

fn change(path: &str, change: ChangeKind) -> FileChange {
    FileChange { path: path.into(), change }
}

#[test]
fn the_same_files_change_nothing() {
    let entries = [file("src/a.rs", b"a"), file("src/b.rs", b"b")];
    let rules = CoverRules::default();
    assert_eq!(changed_since(&receipt_of(&entries, &rules), &entries, &rules), Vec::new());
}

#[test]
fn added_removed_and_modified_files_are_named_in_path_order() {
    let rules = CoverRules::default();
    let then = [file("src/b.rs", b"b"), file("src/d.rs", b"d"), file("src/e.rs", b"e")];
    let now = [file("src/e.rs", b"e"), file("src/d.rs", b"d2"), file("src/c.rs", b"c"), file("src/a.rs", b"a")];
    assert_eq!(
        changed_since(&receipt_of(&then, &rules), &now, &rules),
        vec![
            change("src/a.rs", ChangeKind::Added),
            change("src/b.rs", ChangeKind::Removed),
            change("src/c.rs", ChangeKind::Added),
            change("src/d.rs", ChangeKind::Modified),
        ]
    );
}

#[test]
fn an_executable_bit_flip_alone_is_a_modification() {
    let rules = CoverRules::default();
    let then = [file("run.sh", b"#!/bin/sh\n")];
    let now = [CoverEntry {
        path: "run.sh".into(),
        content: EntryContent::File { executable: true, bytes: b"#!/bin/sh\n".to_vec() },
    }];
    assert_eq!(changed_since(&receipt_of(&then, &rules), &now, &rules), vec![change("run.sh", ChangeKind::Modified)]);
}

#[test]
fn tensile_paths_are_never_reported() {
    let rules = CoverRules::default();
    let then = [file("src/a.rs", b"a")];
    let now = [
        file("src/a.rs", b"a"),
        file("validation/tensile/unit/0011223344556677.json", b"{}"),
        file(".tensile/index.json", b"{}"),
    ];
    let mut made = receipt_of(&then, &rules);
    made.code.files.insert(".tensile/lock".into(), "d1".into());
    made.code.files.insert("validation/tensile/unit/tests-00.txt".into(), "d2".into());
    assert_eq!(changed_since(&made, &now, &rules), Vec::new());
}

#[test]
fn an_ignored_file_is_not_a_change() {
    let rules = CoverRules { ignore: vec!["*.log".into()], also: Vec::new() };
    let then = [file("src/a.rs", b"a")];
    let now = [file("src/a.rs", b"a"), file("build/out.log", b"noise")];
    assert_eq!(changed_since(&receipt_of(&then, &rules), &now, &rules), Vec::new());
}
