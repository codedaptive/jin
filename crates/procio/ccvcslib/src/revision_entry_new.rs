//! `RevisionEntry::new`: an entry built from its kind, id and path.

use super::{RevisionEntry, RevisionEntryKind};

impl RevisionEntry {
    /// The entry `Vcs::files_at_revision` would list for an object `id` of `kind` at `path`.
    pub fn new(kind: RevisionEntryKind, id: impl Into<String>, path: impl Into<String>) -> RevisionEntry {
        RevisionEntry { kind, id: id.into(), path: path.into() }
    }
}
