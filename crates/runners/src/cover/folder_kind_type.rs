//! `FolderKind`: what version control a folder outside the repository holds.
//!
//! It is named `_type` because `folder_kind.rs` holds the function of the same name.

/// The kind of a folder, as `folder_kind` judges it.
pub(crate) enum FolderKind {
    /// An entry that is `.jj` or under one, of any type (folder, file or link): jj's own state, never read.
    JjFolder,
    /// A jj workspace with no `.git`, read as `jj_workspace_entries` gives it.
    JjWorkspace,
    /// A git store (a bare repository, a jj workspace's store) on `commit` (empty when it has none).
    Store { commit: String },
    /// The top of its own repository, on `commit` (empty when it has none) with `changes` not yet committed.
    Checkout { commit: String, changes: Vec<u8> },
    /// Any other folder, walked into.
    Plain,
}
