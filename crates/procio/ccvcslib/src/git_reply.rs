//! What one git call gave back (`GitReply`), before any caller reads it.

/// The outcome of `git_run_with_input` (and `git_run` over it): git's raw stdout on exit 0, its exit and stderr
/// otherwise, or no answer at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GitReply {
    /// Exit 0: stdout as git wrote it, untrimmed.
    Ok(Vec<u8>),
    /// A non-zero exit (`status` is None when a signal ended it), with stderr read as lossy UTF-8.
    Exit { status: Option<i32>, stderr: String },
    /// Git could not be started, its output could not be read, its wait failed, or (bounded calls only)
    /// `wait_bounded` gave up on it.
    Unavailable,
}
