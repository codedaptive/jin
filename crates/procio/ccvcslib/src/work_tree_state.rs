//! `WorkTreeState`: where a tracked path's file stands in the working copy.

/// Where the file of a path the working copy tracks stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkTreeState {
    /// The file is in the working copy.
    CheckedOut,
    /// The system was told to leave it out of the working copy (git: skip-worktree, a sparse checkout's cone).
    LeftOut,
    /// The file is absent from the working copy without the system being told to leave it out: deleted, or outside
    /// a jj sparse folder, which sets no skip-worktree bit.
    Missing,
}
