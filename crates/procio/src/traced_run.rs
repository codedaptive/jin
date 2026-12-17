//! `TracedRun`: what a traced run returns.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::run_report::RunReport;
use crate::unseen::Unseen;

/// Paths used by one process, with its parent so callers can include child tools.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ProcessReads {
    /// Paths attributed to named threads for feedback, independent of the proof trace.
    pub named: BTreeMap<String, BTreeSet<PathBuf>>,
    pub parent: u32,
    pub image: PathBuf,
    pub paths: BTreeMap<PathBuf, crate::ReadKind>,
}

/// A clean run's report with what the tracer saw of it (spec s8, "A learning run").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TracedRun {
    /// The run's report, as `run_clean` gives it.
    pub report: RunReport,
    pub processes: BTreeMap<u32, ProcessReads>,
    /// Every path a process of the run opened, read, listed or asked about: absolute, as the process named it,
    /// resolved at the call against its current folder (or an `*at` call's folder), and unfiltered (the caller
    /// decides what it tracks).
    pub read: BTreeSet<PathBuf>,
    /// How each path in `read` was used, the strongest use kept (a file opened, a folder listed, or a path only
    /// looked at); a path with no entry was opened. Only the macOS tracer tells the kinds apart today.
    pub kinds: BTreeMap<PathBuf, crate::ReadKind>,
    /// Each program whose reads were not seen, and why; empty only when the whole run was seen.
    pub unseen: Vec<Unseen>,
    /// Hardened programs named by the test and the verified SHA-256 of each original or a copy error.
    #[cfg(target_os = "macos")]
    pub tool_copies: BTreeMap<PathBuf, Result<String, String>>,
    /// Processes still alive when their root ended, stopped before the next run.
    pub leftovers: Vec<u32>,
}
