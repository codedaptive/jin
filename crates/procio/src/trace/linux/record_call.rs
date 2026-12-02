//! `record_call`: the absolute path a stopped tracee's call names, read from its memory and its `/proc` links.
//!
//! No sibling unit tests: it reads a live tracee's memory and `/proc` links, which a unit test may not. Its part
//! `resolve_traced_path` has its own; it is proved by `tests/trace_linux.rs` on Linux.

use std::fs;
use std::path::PathBuf;

use crate::trace::linux::read_tracee_path::read_tracee_path;
use crate::trace::linux::resolve_traced_path::resolve_traced_path;
use crate::trace::linux::traced_call::TracedCall;

/// The path `call`, made by `pid` and stopped at its entry, names. A path is read from the tracee's memory and,
/// when relative, resolved against the folder it is relative to as `/proc` shows it now: the working folder
/// (`/proc/<pid>/cwd`) or the folder descriptor's target (`/proc/<pid>/fd/<fd>`). A listing is the listed
/// descriptor's target, kept only when it is a path (sockets and pipes read as `socket:[..]`, `pipe:[..]`).
/// `None` when nothing could be read.
pub(crate) fn record_call(pid: i32, call: TracedCall) -> Option<PathBuf> {
    let fd_link = |fd: i32| fs::read_link(format!("/proc/{pid}/fd/{fd}")).ok();
    match call {
        TracedCall::Path { dirfd, addr } => {
            let path = read_tracee_path(pid, addr)?;
            // An absolute path needs no base: skip the link read it would cost on every call.
            let base = match dirfd {
                _ if path.has_root() => None,
                None => fs::read_link(format!("/proc/{pid}/cwd")).ok(),
                Some(fd) => fd_link(fd),
            };
            resolve_traced_path(&path, base.as_deref(), dirfd.is_some())
        }
        TracedCall::Listing { fd } => fd_link(fd).filter(|target| target.has_root()),
    }
}
