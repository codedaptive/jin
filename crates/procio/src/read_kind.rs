//! `ReadKind`: how a traced process used a path.

/// How a path was used, weakest first: only looked at (stat, access, getattrlist), listed (a folder opened for its
/// entries), or opened (its contents read). A caller registers a probed path on whether it exists, a listed folder on
/// its member names, and an opened file on its contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReadKind {
    Probe,
    List,
    Open,
    /// A successful write-capable open. Its contents still count as an input.
    Write,
    /// This run created the file with a successful exclusive open.
    Create,
}
