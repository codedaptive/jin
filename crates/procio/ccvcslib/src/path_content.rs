//! `PathContent`: what the working tree holds at one path, as `Vcs::uncommitted_paths` answers it
//! (`UncommittedPath.content`).

/// The content at one working-copy path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathContent {
    /// The blob id of the working-tree bytes at the path.
    Id(String),
    /// Nothing at the path (the fork's forty zeros for a deleted path).
    Missing,
    /// A folder at the path, which git reports for a changed nested repository (the fork's `submodule`).
    Folder,
}
