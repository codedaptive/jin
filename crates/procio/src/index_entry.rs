//! `IndexEntry`: one path in the git index, and where its file stands in the work tree.

use std::path::PathBuf;

use crate::work_tree_state::WorkTreeState;

/// One path in the git index, as `index_files` lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexEntry {
    /// The path relative to the top of the repository, its bytes kept exactly as git printed them (not-UTF-8 names
    /// included).
    pub path: PathBuf,
    /// Whether its file is checked out, marked skip-worktree, or missing from the work tree.
    pub state: WorkTreeState,
}
