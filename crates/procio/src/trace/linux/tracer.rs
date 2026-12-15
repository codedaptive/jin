//! `Tracer`: the state of a ptrace tracer following a run's whole process tree.
//!
//! No sibling unit tests: plain data. Its methods (`Tracer::start`, `Tracer::step`) drive live tracees and are
//! proved by `tests/trace_linux.rs` on Linux.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use crate::trace::linux::wait_event::WaitEvent;
use crate::unseen::Unseen;

/// The processes and threads being traced, the paths they named, the programs whose reads were not seen, and how
/// the run's program ended.
pub(crate) struct Tracer {
    /// The run's program: the root of the traced tree, and the child this process started.
    pub(crate) root: i32,
    pub(crate) named_reads: bool,
    pub(crate) groups: HashMap<i32, u32>,
    pub(crate) processes: std::collections::BTreeMap<u32, crate::traced_run::ProcessReads>,
    /// Write-capable opens awaiting a successful exit stop, by thread id.
    pub(crate) pending: HashMap<i32, (PathBuf, crate::ReadKind)>,
    /// Whether each thread has entered a syscall and has yet to return.
    pub(crate) tracees: HashMap<i32, bool>,
    /// Every path a tracee opened, read, listed, ran or asked about, made absolute.
    pub(crate) read: BTreeSet<PathBuf>,
    /// How each path in `read` was used, the strongest use kept.
    pub(crate) kinds: std::collections::BTreeMap<PathBuf, crate::ReadKind>,
    /// Each program of the run named unseen, once, with why (`Compat32`, `ReadLost`).
    pub(crate) unseen: Vec<Unseen>,
    /// How the root ended, once it has: an `Exited` or `Killed` event.
    pub(crate) root_end: Option<WaitEvent>,
}
