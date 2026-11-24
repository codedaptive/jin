//! `TrackedEntry`: one path the working copy tracks, as `Vcs::tracked_entries` lists it.

use super::WorkTreeState;
use std::path::PathBuf;

/// A tracked path and where its file stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedEntry {
    /// The path relative to the top of the working copy; on unix the bytes the system printed, as they are.
    pub path: PathBuf,
    /// Where the path's file stands in the working copy.
    pub state: WorkTreeState,
}
