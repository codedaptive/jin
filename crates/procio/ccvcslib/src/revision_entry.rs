//! `RevisionEntry`: one entry a revision holds, as `Vcs::files_at_revision` lists it.

/// A file, link or nested repository held by a revision. `RevisionEntry::new` builds one from its kind, filling in
/// the mode; `RevisionEntry::kind` reads which kind it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionEntry {
    /// The entry's mode, six octal digits: 100644 a file, 100755 an executable file, 120000 a link, 160000 a
    /// nested repository.
    pub mode: String,
    /// The stored object's id; for a nested repository, the revision it is held at.
    pub id: String,
    /// The entry's path from the top of the working copy, its folders separated by `/`.
    pub path: String,
}
