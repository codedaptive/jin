//! `RevisionEntryKind`: what a `RevisionEntry` is.

/// The kind of entry a revision holds, one per mode `git ls-tree -r` prints; `parse_tree_listing` gives each listed
/// entry its kind from git's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevisionEntryKind {
    /// Mode 100644: a file.
    File,
    /// Mode 100755: an executable file.
    ExecutableFile,
    /// Mode 120000: a link.
    Link,
    /// Mode 160000: a nested repository, held at a revision.
    NestedRepository,
}
