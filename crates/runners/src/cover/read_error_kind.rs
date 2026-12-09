//! `ReadErrorKind`: which step of a folder read failed.

/// Which step of `read_folder_typed` failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadErrorKind {
    /// Listing which paths are absent from the folder failed (`folder_absences`: in a git folder its sparse state or a
    /// path's presence on disk; in a jj workspace, jj could not run or failed). It is the first step that asks jj,
    /// which a missing jj breaks in a folder git can list.
    AbsentListing,
    /// Any other step, for example listing the folder's files with git or its submodules, reading its index, reading
    /// the left-out paths from the index or jj's working-copy commit, or reading an entry.
    Other,
}
