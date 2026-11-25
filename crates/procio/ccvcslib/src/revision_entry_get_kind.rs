//! `RevisionEntry::kind`: what an entry is.

use super::{RevisionEntry, RevisionEntryKind};

impl RevisionEntry {
    /// The kind the entry was built with: by `RevisionEntry::new`, or from git's mode when `Vcs::files_at_revision`
    /// lists it.
    pub fn kind(&self) -> RevisionEntryKind {
        self.kind
    }
}
