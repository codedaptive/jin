use std::path::PathBuf;

use ccvcslib::{RevisionEntryKind, TrackedEntry, WorkTreeState};

use super::absence::Absence;
use super::absent_entry::AbsentEntry;
use super::unseen_paths::unseen_paths;

/// A row: its name, the tracked paths with git's state, the paths `absent` lists with why, and the paths expected.
type Row = (
    &'static str,
    Vec<(PathBuf, WorkTreeState)>,
    &'static [(&'static str, Absence)],
    &'static [&'static str],
);

fn tracked(path: &str, state: WorkTreeState) -> (PathBuf, WorkTreeState) {
    (PathBuf::from(path), state)
}

#[test]
fn unseen_paths_lists_bit_only_paths_absent_does_not() {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<Row> = vec![
        ("nothing tracked", Vec::new(), &[], &[]),
        ("a checked-out path", vec![tracked("a.txt", WorkTreeState::CheckedOut)], &[], &[]),
        ("a missing path", vec![tracked("a.txt", WorkTreeState::Missing)], &[("a.txt", Absence::Deleted)], &[]),
        ("a bit-only path on disk", vec![tracked("a.txt", WorkTreeState::LeftOut)], &[], &["a.txt"]),
        (
            "a bit-only path deleted",
            vec![tracked("a.txt", WorkTreeState::LeftOut)],
            &[("a.txt", Absence::Deleted)],
            &["a.txt"],
        ),
        ("a bit path left out", vec![tracked("a.txt", WorkTreeState::LeftOut)], &[("a.txt", Absence::LeftOut)], &[]),
        (
            "mixed, order kept",
            vec![
                tracked("z.txt", WorkTreeState::LeftOut),
                tracked("k.txt", WorkTreeState::CheckedOut),
                tracked("o.txt", WorkTreeState::LeftOut),
                tracked("a.txt", WorkTreeState::LeftOut),
            ],
            &[("o.txt", Absence::LeftOut), ("a.txt", Absence::Deleted)],
            &["z.txt", "a.txt"],
        ),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let bad = PathBuf::from(std::ffi::OsStr::from_bytes(b"bad\xff"));
        rows.push(("a path that is not UTF-8", vec![(bad, WorkTreeState::LeftOut)], &[], &[]));
    }
    let mut failures = Vec::new();
    for (name, entries, absent, expected) in rows {
        let entries: Vec<TrackedEntry> = entries
            .into_iter()
            .map(|(path, state)| TrackedEntry { path, kind: RevisionEntryKind::File, state })
            .collect();
        let absent: Vec<AbsentEntry> = absent
            .iter()
            .map(|(path, absence)| AbsentEntry {
                path: (*path).to_owned(),
                absence: *absence,
                kind: RevisionEntryKind::File,
                id: None,
            })
            .collect();
        let got = unseen_paths(&entries, &absent);
        if got != expected {
            failures.push(format!("{name}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
