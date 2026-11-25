//! `RevisionEntryKind`: what a `RevisionEntry` is, read from its mode by `RevisionEntryKind::of`.

/// The kind of entry a revision holds, one per mode `git ls-tree -r` prints.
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
