//! `ProcessReport`: what the tracer's library reported for one process.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// One process's report file, parsed (`parse_report`).
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ProcessReport {
    /// The process's own program; `None` when its `image` line is missing.
    pub image: Option<PathBuf>,
    pub read: BTreeMap<PathBuf, crate::ReadKind>,
    /// The processes it started with the library loaded: pid and program.
    pub children: Vec<(u32, PathBuf)>,
    /// The processes it started that the library could not be loaded into: pid and program.
    pub unseen: Vec<(u32, PathBuf)>,
}
