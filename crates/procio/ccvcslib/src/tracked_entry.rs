//! `TrackedEntry`: one path the working copy tracks, as `Vcs::tracked_entries` lists it.

use super::{RevisionEntryKind, WorkTreeState};
use std::path::PathBuf;

/// A tracked path, its kind and where its file stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedEntry {
    /// The path relative to the top of the working copy; on unix the bytes the system printed, as they are.
    pub path: PathBuf,
    /// The kind of the path's first index entry (for an unmerged path, its lowest stage), from that entry's mode, so
    /// it holds on a system that cannot show an exec bit or a link (a link checked out as a plain file under
    /// `core.symlinks=false` still reads Link).
    pub kind: RevisionEntryKind,
    /// Where the path's file stands in the working copy.
    pub state: WorkTreeState,
}
