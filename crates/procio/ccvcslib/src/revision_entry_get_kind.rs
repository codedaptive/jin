//! `RevisionEntry::kind`: what an entry is, for every entry.

use super::{RevisionEntry, RevisionEntryKind};

impl RevisionEntry {
    /// The entry's kind: modes 100644, 100755, 120000 and 160000 give their kinds through `RevisionEntryKind::of`.
    /// ccvcslib never lists any other mode (`parse_tree_listing` fails on one), so only an entry built by hand with
    /// another mode reaches the fallback, and it reads as `File`.
    pub fn kind(&self) -> RevisionEntryKind {
        RevisionEntryKind::of(self).unwrap_or(RevisionEntryKind::File)
    }
}
