//! `tracee_unseen`: a traced process named unseen, by the program it runs.
//!
//! No sibling unit tests: it reads a live process's `/proc`, which a unit test may not. It is proved by
//! `tests/trace_linux.rs` on Linux.

use std::fs;
use std::path::PathBuf;

use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

/// `pid` named unseen for `why`: the program is its `/proc/<pid>/exe`, or `process <pid>` when that link cannot be
/// read (the process is gone, or the link is refused).
pub(crate) fn tracee_unseen(pid: i32, why: UnseenWhy) -> Unseen {
    let program = fs::read_link(format!("/proc/{pid}/exe")).unwrap_or_else(|_| PathBuf::from(format!("process {pid}")));
    Unseen { program, why }
}
