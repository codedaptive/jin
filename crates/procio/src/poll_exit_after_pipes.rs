//! `poll_exit_after_pipes`: one poll of a bounded wait that asks for the child's exit only once its pipes are done.

use std::io;

/// `Ok(None)` while `pipes_done()` is false, without calling `try_wait`; once it is true, `try_wait()`'s answer.
///
/// The order matters because `try_wait` reaps an exited child, and the reap frees its pid. On a timeout `stop` kills
/// the child's process group by that pid, so procio does not reap the child until the pipes are done and no timeout
/// can follow. A reaper outside procio can still reap it first (see `run`'s `stop`).
pub(crate) fn poll_exit_after_pipes<T>(
    pipes_done: impl Fn() -> bool,
    try_wait: impl FnOnce() -> io::Result<Option<T>>,
) -> io::Result<Option<T>> {
    if !pipes_done() {
        return Ok(None);
    }
    try_wait()
}
