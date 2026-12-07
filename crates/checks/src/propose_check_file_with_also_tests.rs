use std::collections::BTreeMap;

use crate::test_reader::TestReader;
use crate::{package_cover, propose_check_file_with_also, read_checks, CheckFile, Cover, EntryKind, Proposal, Shape};

/// One proposed check: its id, the folder its package cover must hold (`None` when it covers the whole repository),
/// and its run words.
pub(crate) type Proposed = (&'static str, Option<&'static str>, &'static [&'static str]);

/// What `propose_check_file_with_also` with no `also` paths gives for a repository.
#[derive(Debug)]
pub(crate) enum Want {
    /// A file with these shapes, which reads back as exactly these checks, in order.
    File(Vec<Shape>, Vec<Proposed>),
    NoShape(&'static str),
    /// An unresolved error: the message's start and end.
    Unresolved(&'static str, &'static str),
    ReadFailure,
}

/// How an unresolved message about a file that is not valid TOML ends, after the parser's own text.
pub(crate) const NOT_TOML_END: &str = "), so the check file proposal cannot read it: fix it, or write jin.toml by hand";

/// A row's name, the repository's entries, the paths whose read is refused, and what `propose_check_file_with_also`
/// with no `also` paths gives.
pub(crate) type Row = (&'static str, Vec<(String, EntryKind, Vec<u8>)>, Vec<&'static str>, Want);

/// Runs each row through `propose_check_file_with_also` with no `also` paths and fails naming every row that does
/// not give what it wants.
pub(crate) fn assert_rows(rows: Vec<Row>) {
    let mut failures = Vec::new();
    for (name, entries, refused, want) in rows {
        let reader = TestReader { entries, refused };
        let got = propose_check_file_with_also(&reader, &BTreeMap::new());
        let wrong = match (&got, &want) {
            (Ok(Proposal::File { shapes, text }), Want::File(want_shapes, checks)) => {
                if shapes != want_shapes {
                    Some(format!("shapes {shapes:?}"))
                } else {
                    reads_back(&reader, text, checks)
                }
            }
            (Ok(Proposal::NoShape { why }), Want::NoShape(want_why)) => (why != want_why).then(|| format!("why {why}")),
            (Err(e), Want::Unresolved(start, end)) => {
                let message = e.to_string();
                (e.is_read_failure() || !message.starts_with(start) || !message.ends_with(end))
                    .then(|| format!("error {e}"))
            }
            (Err(e), Want::ReadFailure) => (!e.is_read_failure()).then(|| format!("error {e}")),
            _ => Some(format!("got {got:?}")),
        };
        if let Some(wrong) = wrong {
            failures.push(format!("{name}: want {want:?}, {wrong}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// What is wrong with `text` read back as `jin.toml` against the expected checks, or `None` when nothing is: a
/// problem, a different id or run, a package check whose cover names a package or does not resolve to hold its
/// folder, or a cover of another kind than expected.
fn reads_back(reader: &TestReader, text: &str, expected: &[Proposed]) -> Option<String> {
    let in_repo = |path: &str| reader.entries.iter().any(|(entry, kind, _)| entry == path && *kind == EntryKind::File);
    let checked = read_checks(&[CheckFile { path: "jin.toml".into(), text: text.to_owned() }], &in_repo);
    if !checked.problems.is_empty() {
        return Some(format!("problems {:?}", checked.problems));
    }
    let ids: Vec<&str> = checked.checks.iter().map(|check| check.id.as_str()).collect();
    let want_ids: Vec<&str> = expected.iter().map(|(id, _, _)| *id).collect();
    if ids != want_ids {
        return Some(format!("ids {ids:?}"));
    }
    for (check, (id, folder, run)) in checked.checks.iter().zip(expected) {
        if check.run != *run {
            return Some(format!("{id} runs {:?}", check.run));
        }
        let cover = match (&check.cover, folder) {
            (Cover::Package(None), Some(folder)) => package_cover(check, reader).map(|paths| paths.iter().any(|p| p == folder)),
            (Cover::Repository, None) => Ok(true),
            _ => Ok(false),
        };
        if cover != Ok(true) {
            return Some(format!("{id} covers {:?}, package cover {cover:?}", check.cover));
        }
    }
    None
}
