//! `left_out_reads`: where the content of each path the folder's sparse patterns leave out is read from.

use std::collections::{BTreeMap, BTreeSet};

use ccvcslib::RevisionEntryKind;

use super::absence::Absence;
use super::absent_entry::AbsentEntry;

/// A path to read from a commit: the path, its kind and the object id to read.
type FromCommit = (String, RevisionEntryKind, String);

/// A path to read from the index: the path and its kind.
type FromIndex = (String, RevisionEntryKind);

/// The `LeftOut` entries of `absent` sorted by where their content is read, as `(from_commit, from_index, left_out)`;
/// a `Deleted` entry is in none of them. `from_commit` holds each path with its kind and the object id to read: the id
/// jj's working-copy commit holds for it when it has one, else, for a nested repository, the commit its gitlink in
/// `gitlinks` pins. `from_index` holds each path with neither, with its kind, to read from the index; a path that is
/// not a nested repository never takes a gitlink's pin. `left_out` holds every `LeftOut` path.
pub(crate) fn left_out_reads(
    absent: Vec<AbsentEntry>,
    gitlinks: &BTreeMap<String, String>,
) -> (Vec<FromCommit>, Vec<FromIndex>, BTreeSet<String>) {
    let mut from_commit = Vec::new();
    let mut from_index = Vec::new();
    let mut left_out = BTreeSet::new();
    for entry in absent.into_iter().filter(|entry| entry.absence == Absence::LeftOut) {
        left_out.insert(entry.path.clone());
        let pin = match entry.kind {
            RevisionEntryKind::NestedRepository => gitlinks.get(&entry.path),
            _ => None,
        };
        match (entry.id, pin) {
            (Some(id), _) => from_commit.push((entry.path, entry.kind, id)),
            (None, Some(pin)) => from_commit.push((entry.path, entry.kind, pin.clone())),
            (None, None) => from_index.push((entry.path, entry.kind)),
        }
    }
    (from_commit, from_index, left_out)
}
