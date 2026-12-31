use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::process_reads::ProcessReads;
use crate::run_report::RunReport;
use crate::unseen::Unseen;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TracedRun {
    pub report: RunReport,
    pub processes: BTreeMap<u32, ProcessReads>,
    pub read: BTreeSet<PathBuf>,
    pub kinds: BTreeMap<PathBuf, crate::ReadKind>,
    pub unresolved: BTreeSet<PathBuf>,
    pub removed: BTreeSet<PathBuf>,
    pub renamed: BTreeMap<PathBuf, PathBuf>,
    pub unresolved_removed: BTreeSet<PathBuf>,
    pub unresolved_rename_from: BTreeSet<PathBuf>,
    pub unresolved_rename_to: BTreeSet<PathBuf>,
    pub unseen: Vec<Unseen>,
    #[cfg(target_os = "macos")]
    pub tool_copies: BTreeMap<PathBuf, Result<String, String>>,
}
