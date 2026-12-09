use std::collections::HashSet;

use ccvcslib::RevisionEntryKind;

use super::absence::Absence;
use super::absent_entry::AbsentEntry;
use super::deleted_paths::deleted_paths;

/// A row: its name, the paths `absent` lists with why, and the paths expected.
type Row = (&'static str, &'static [(&'static str, Absence)], &'static [&'static str]);

#[test]
fn deleted_paths_keeps_only_deletions() {
    let rows: Vec<Row> = vec![
        ("nothing absent", &[], &[]),
        ("only left out", &[("a.txt", Absence::LeftOut), ("b.txt", Absence::LeftOut)], &[]),
        ("only deleted", &[("a.txt", Absence::Deleted), ("b.txt", Absence::Deleted)], &["a.txt", "b.txt"]),
        (
            "mixed",
            &[("a.txt", Absence::LeftOut), ("b.txt", Absence::Deleted), ("c/d.txt", Absence::Deleted)],
            &["b.txt", "c/d.txt"],
        ),
    ];
    let mut failures = Vec::new();
    for (name, absent, expected) in rows {
        let absent: Vec<AbsentEntry> = absent
            .iter()
            .map(|(path, absence)| AbsentEntry {
                path: (*path).to_owned(),
                absence: *absence,
                kind: RevisionEntryKind::File,
                id: None,
            })
            .collect();
        let expected: HashSet<String> = expected.iter().map(|path| (*path).to_owned()).collect();
        let got = deleted_paths(&absent);
        if got != expected {
            failures.push(format!("{name}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
