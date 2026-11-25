//! `RevisionEntryKind::of`: an entry's kind, from its mode.

use super::kind_of_mode::kind_of_mode;
use super::{RevisionEntry, RevisionEntryKind};

impl RevisionEntryKind {
    /// The kind `entry`'s mode names, by `kind_of_mode`: 100644, 100755, 120000 or 160000. Any other mode is None:
    /// git writes only these four modes, so its listings print them for every entry git wrote; a tree or index
    /// another tool wrote can hold another mode, and this gives None for it.
    pub fn of(entry: &RevisionEntry) -> Option<RevisionEntryKind> {
        kind_of_mode(&entry.mode)
    }
}
