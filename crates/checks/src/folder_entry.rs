//! One entry of a folder listing.

use crate::EntryKind;

/// One entry git sees directly in a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderEntry {
    /// The entry's own name, not a path.
    pub name: String,
    /// What the entry is.
    pub kind: EntryKind,
}
