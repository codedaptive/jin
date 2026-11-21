//! What one entry of a folder listing is.

/// The kind of a folder entry as git sees it. A submodule or nested repository is a `Folder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// A regular file.
    File,
    /// A symbolic link; never followed.
    Link,
    /// A folder, a submodule or a nested repository.
    Folder,
}
