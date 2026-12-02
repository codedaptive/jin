//! `record_call`: the absolute path a stopped tracee's call names, read from its memory and its `/proc` links.
//!
//! No sibling unit tests: it reads a live tracee's memory and `/proc` links, which a unit test may not. Its parts
//! `resolve_traced_path` and `read_lost` have their own; it is proved by `tests/trace_linux.rs` on Linux.

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::trace::linux::read_lost::read_lost;
use crate::trace::linux::read_tracee_path::read_tracee_path;
use crate::trace::linux::resolve_traced_path::resolve_traced_path;
use crate::trace::linux::traced_call::TracedCall;
use crate::unseen_why::UnseenWhy;

/// The path `call`, made by `pid` and stopped at its entry, names. A path is read from the tracee's memory and,
/// when relative, resolved against the folder it is relative to as `/proc` shows it now: the working folder
/// (`/proc/<pid>/cwd`) or the folder descriptor's target (`/proc/<pid>/fd/<fd>`). A listing is the listed
/// descriptor's target, kept only when it is a path (sockets and pipes read as `socket:[..]`, `pipe:[..]`).
/// `Ok(None)` when the call names nothing that is read: no path in its memory, a folder or descriptor that is gone
/// (`read_lost` false), a path that does not resolve, or a listing of something that is not a path.
/// `Err(ReadLost)` when the memory or a link could not be read while the tracee was alive (`read_lost` true).
pub(crate) fn record_call(pid: i32, call: TracedCall) -> Result<Option<PathBuf>, UnseenWhy> {
    let link = |name: String| seen(fs::read_link(format!("/proc/{pid}/{name}")).map(Some));
    match call {
        TracedCall::Path { dirfd, addr } => {
            let Some(path) = seen(read_tracee_path(pid, addr))? else {
                return Ok(None);
            };
            // An absolute path needs no base: skip the link read it would cost on every call.
            let base = match dirfd {
                _ if path.has_root() => None,
                None => link("cwd".to_owned())?,
                Some(fd) => link(format!("fd/{fd}"))?,
            };
            Ok(resolve_traced_path(&path, base.as_deref(), dirfd.is_some()))
        }
        TracedCall::Listing { fd } => Ok(link(format!("fd/{fd}"))?.filter(|target| target.has_root())),
    }
}

/// What a read of the tracee gave: its value; `Err(ReadLost)` for an error that lost what the call read; `Ok(None)`
/// for one that means there was nothing to read.
fn seen<T>(read: io::Result<Option<T>>) -> Result<Option<T>, UnseenWhy> {
    match read {
        Ok(value) => Ok(value),
        Err(error) if read_lost(&error) => Err(UnseenWhy::ReadLost),
        Err(_) => Ok(None),
    }
}
