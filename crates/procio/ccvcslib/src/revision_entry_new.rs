//! `RevisionEntry::new`: an entry built from its kind, its mode filled in.

use super::{RevisionEntry, RevisionEntryKind};

impl RevisionEntry {
    /// The entry `Vcs::files_at_revision` would list for an object `id` of `kind` at `path`: its mode is the one git
    /// writes for that kind (100644 a file, 100755 an executable file, 120000 a link, 160000 a nested repository).
    pub fn new(kind: RevisionEntryKind, id: impl Into<String>, path: impl Into<String>) -> RevisionEntry {
        RevisionEntry { mode: mode(kind).to_owned(), id: id.into(), path: path.into() }
    }
}

/// The mode git writes for `kind`.
fn mode(kind: RevisionEntryKind) -> &'static str {
    match kind {
        RevisionEntryKind::File => "100644",
        RevisionEntryKind::ExecutableFile => "100755",
        RevisionEntryKind::Link => "120000",
        RevisionEntryKind::NestedRepository => "160000",
    }
}
