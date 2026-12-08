//! `AbsentEntry`: one tracked path whose file is not in the folder, with what keys it.

use ccvcslib::RevisionEntryKind;

use super::absence::Absence;

/// A path the folder's commit or index holds whose file is not on disk, or in a git folder one the sparse patterns
/// leave out, which may be on disk, as `folder_absences` decides it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AbsentEntry {
    /// The path from the top of the repository, its folders separated by `/`.
    pub path: String,
    /// Whether the folder's sparse patterns leave it out or it is deleted.
    pub absence: Absence,
    /// Its kind: from jj's working-copy commit for a path a jj workspace leaves out, else from git's index.
    pub kind: RevisionEntryKind,
    /// The object id jj's working-copy commit holds for a path a jj workspace leaves out; `None` for a git folder's
    /// left-out path, whose id the index holds, and for a deletion.
    pub id: Option<String>,
}
