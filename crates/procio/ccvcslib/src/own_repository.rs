//! `OwnRepository`: whether a folder holds a repository of its own.

/// What a folder's own repository entry makes it, for deciding whether to index it as separate code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnRepository {
    /// The folder has no repository entry of its own.
    None,
    /// The folder is a repository of its own (its own store, or a pointer to a nested repository's store): distinct
    /// code to index.
    Embedded,
    /// The folder is another working copy of a repository whose store is elsewhere, so indexing it would duplicate
    /// that repository.
    OtherWorkingCopy,
}
