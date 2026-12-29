//! `Tracer`: the state of a ptrace tracer following a run's whole process tree.
//!
//! No sibling unit tests: plain data. Its methods (`Tracer::start`, `Tracer::step`) drive live tracees and are
//! proved by `tests/trace_linux.rs` on Linux.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use crate::trace::linux::wait_event::WaitEvent;
use crate::unseen::Unseen;

pub(crate) struct Tracer {
    pub(crate) root: i32,
    pub(crate) named_reads: bool,
    pub(crate) groups: HashMap<i32, u32>,
    pub(crate) processes: std::collections::BTreeMap<u32, crate::process_reads::ProcessReads>,
    pub(crate) pending: HashMap<i32, crate::trace::linux::change::Change>,
    pub(crate) tracees: HashMap<i32, bool>,
    pub(crate) read: BTreeSet<PathBuf>,
    pub(crate) kinds: std::collections::BTreeMap<PathBuf, crate::ReadKind>,
    pub(crate) unresolved: BTreeSet<PathBuf>,
    pub(crate) unseen: Vec<Unseen>,
    pub(crate) root_end: Option<WaitEvent>,
}
