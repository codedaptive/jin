//! `RevisionEntryKind::of`: an entry's kind, from its mode.

use super::{RevisionEntry, RevisionEntryKind};

impl RevisionEntryKind {
    /// The kind `entry`'s mode names: 100644, 100755, 120000 or 160000. Any other mode is None: `git ls-tree -r`
    /// prints only those four, since git normalises modes when it reads a tree.
    pub fn of(entry: &RevisionEntry) -> Option<RevisionEntryKind> {
        match entry.mode.as_str() {
            "100644" => Some(RevisionEntryKind::File),
            "100755" => Some(RevisionEntryKind::ExecutableFile),
            "120000" => Some(RevisionEntryKind::Link),
            "160000" => Some(RevisionEntryKind::NestedRepository),
            _ => None,
        }
    }
}
