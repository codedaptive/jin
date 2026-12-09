//! `deleted_paths`: the paths `folder_absences` lists as deletions, the folder's own edits.

use std::collections::HashSet;

use super::absence::Absence;
use super::absent_entry::AbsentEntry;

/// The path of every entry of `absent` whose absence is `Deleted`; a `LeftOut` path is not among them.
pub(crate) fn deleted_paths(absent: &[AbsentEntry]) -> HashSet<String> {
    absent.iter().filter(|entry| entry.absence == Absence::Deleted).map(|entry| entry.path.clone()).collect()
}
