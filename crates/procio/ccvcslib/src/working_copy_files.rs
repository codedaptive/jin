//! `WorkingCopyFiles`: what a working copy lists as its files.

/// The files of a working copy, as paths relative to the folder asked about, each list in the order the
/// version-control system printed it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkingCopyFiles {
    /// Tracked files (nested repositories excluded; skip-worktree entries whose file is missing are left out).
    pub tracked: Vec<String>,
    /// Tracked entries that are other repositories, recorded by revision rather than content.
    pub nested: Vec<String>,
    /// Untracked, not-ignored entries; one ending in `/` is a folder the version-control system will not enter.
    pub untracked: Vec<String>,
}
