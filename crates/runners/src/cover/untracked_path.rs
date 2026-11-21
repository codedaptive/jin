//! `UntrackedPath`: one untracked, non-ignored path of a repository, as read from disk.

/// An untracked path and what stands there. A nested repository's `content` is its commit (empty when it has
/// none), a NUL, then its own changes not yet committed, laid out the same way as the repository it sits in.
#[derive(Debug)]
pub(crate) enum UntrackedPath {
    File { path: String, executable: bool, bytes: Vec<u8> },
    Link { path: String, target: Vec<u8> },
    Repository { path: String, content: Vec<u8> },
}
