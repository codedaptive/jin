use cjin_runner::StepFault;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub(super) struct FailedReads {
    pub(super) fault: StepFault,
    pub(super) started: SystemTime,
    pub(super) reads: BTreeSet<PathBuf>,
    pub(super) kinds: BTreeMap<PathBuf, &'static str>,
    pub(super) evidence: cjin_rows::RunEvidence,
    pub(super) unresolved: BTreeSet<PathBuf>,
}
