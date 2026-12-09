use std::collections::{BTreeMap, BTreeSet};

use ccvcslib::RevisionEntryKind;

use super::absence::Absence;
use super::absent_entry::AbsentEntry;
use super::left_out_reads::left_out_reads;

/// An absent entry: its path, why it is absent, its kind, and the id jj's working-copy commit holds for it.
type Absent = (&'static str, Absence, RevisionEntryKind, Option<&'static str>);

/// A row: its name, the absent entries, the gitlinks with their pins, and the expected from_commit, from_index and
/// left_out.
type Row = (
    &'static str,
    Vec<Absent>,
    &'static [(&'static str, &'static str)],
    Vec<(&'static str, RevisionEntryKind, &'static str)>,
    Vec<(&'static str, RevisionEntryKind)>,
    &'static [&'static str],
);

#[test]
fn left_out_reads_sorts_by_id_pin_or_index() {
    use RevisionEntryKind::{File, NestedRepository};
    let rows: Vec<Row> = vec![
        ("a deletion is ignored", vec![("a.txt", Absence::Deleted, File, Some("1111"))], &[], vec![], vec![], &[]),
        (
            "an id reads from the commit",
            vec![("a.txt", Absence::LeftOut, File, Some("1111"))],
            &[],
            vec![("a.txt", File, "1111")],
            vec![],
            &["a.txt"],
        ),
        (
            "a nested repository with no id reads at its pin",
            vec![("sub", Absence::LeftOut, NestedRepository, None)],
            &[("sub", "2222")],
            vec![("sub", NestedRepository, "2222")],
            vec![],
            &["sub"],
        ),
        (
            "a nested repository's id wins over its pin",
            vec![("sub", Absence::LeftOut, NestedRepository, Some("1111"))],
            &[("sub", "2222")],
            vec![("sub", NestedRepository, "1111")],
            vec![],
            &["sub"],
        ),
        (
            "a nested repository with no id and no pin reads from the index",
            vec![("sub", Absence::LeftOut, NestedRepository, None)],
            &[],
            vec![],
            vec![("sub", NestedRepository)],
            &["sub"],
        ),
        (
            "a file takes no gitlink's pin",
            vec![("a.txt", Absence::LeftOut, File, None)],
            &[("a.txt", "2222")],
            vec![],
            vec![("a.txt", File)],
            &["a.txt"],
        ),
        (
            "left out holds every left-out path",
            vec![
                ("a.txt", Absence::LeftOut, File, Some("1111")),
                ("b.txt", Absence::Deleted, File, None),
                ("c.txt", Absence::LeftOut, File, None),
                ("sub", Absence::LeftOut, NestedRepository, None),
            ],
            &[("sub", "2222")],
            vec![("a.txt", File, "1111"), ("sub", NestedRepository, "2222")],
            vec![("c.txt", File)],
            &["a.txt", "c.txt", "sub"],
        ),
    ];
    let mut failures = Vec::new();
    for (name, absent, gitlinks, commit, index, left) in rows {
        let absent: Vec<AbsentEntry> = absent
            .into_iter()
            .map(|(path, absence, kind, id)| AbsentEntry {
                path: path.to_owned(),
                absence,
                kind,
                id: id.map(str::to_owned),
            })
            .collect();
        let gitlinks: BTreeMap<String, String> =
            gitlinks.iter().map(|(path, pin)| ((*path).to_owned(), (*pin).to_owned())).collect();
        let expected = (
            commit.into_iter().map(|(path, kind, id)| (path.to_owned(), kind, id.to_owned())).collect::<Vec<_>>(),
            index.into_iter().map(|(path, kind)| (path.to_owned(), kind)).collect::<Vec<_>>(),
            left.iter().map(|path| (*path).to_owned()).collect::<BTreeSet<String>>(),
        );
        let got = left_out_reads(absent, &gitlinks);
        if got != expected {
            failures.push(format!("{name}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
