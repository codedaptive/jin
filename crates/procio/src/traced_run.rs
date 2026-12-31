use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::run_report::RunReport;
use crate::unseen::Unseen;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ProcessReads {
    pub named: BTreeMap<String, BTreeSet<PathBuf>>,
    pub parent: u32,
    pub image: PathBuf,
    pub paths: BTreeMap<PathBuf, crate::ReadKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TracedRun {
    pub report: RunReport,
    pub processes: BTreeMap<u32, ProcessReads>,
    pub read: BTreeSet<PathBuf>,
    pub kinds: BTreeMap<PathBuf, crate::ReadKind>,
    pub unseen: Vec<Unseen>,
}
