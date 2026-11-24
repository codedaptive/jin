//! `UncommittedPath`: one path `Vcs::uncommitted_paths` lists, with what the working tree holds there.

use super::PathContent;

/// One uncommitted path and its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UncommittedPath {
    /// The raw bytes git printed for the path, relative to the working copy's top level.
    pub path: Vec<u8>,
    /// What the working tree holds at the path.
    pub content: PathContent,
}
