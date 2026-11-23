//! `WorkTreeState`: where an index entry's file stands in the work tree.

/// Where an index entry's file stands in the work tree, as `index_files` reports it. Skip-worktree and missing are
/// kept apart because they call for different fixes: one is git's sparse checkout, the other a deleted file or jj's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkTreeState {
    /// In the index, and its file is in the work tree as far as git reports.
    CheckedOut,
    /// Git marks it skip-worktree: it is outside a git sparse checkout's cone, and git does not look at the work tree
    /// for it.
    SkipWorktree,
    /// In the index, its file absent from the work tree: deleted, or outside a jj sparse folder's cone, since jj sets
    /// no skip-worktree bits.
    Missing,
}
