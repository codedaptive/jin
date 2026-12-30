use cjin_cases::TestCase;
use cjin_runner::MetFault;
use cjin_store::{Faults, RunnerKinds, StagedRun};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Launch {
    pub watch: cjin_rows::WatchMode,
    pub roots: BTreeMap<String, String>,
    pub files: BTreeMap<String, String>,
    pub kinds: RunnerKinds,
    pub per_case: BTreeSet<String>,
    pub candidates: BTreeSet<String>,
    pub exclusive: BTreeSet<String>,
    pub durations: BTreeMap<String, i64>,
    pub file_durations: BTreeMap<String, i64>,
    pub left_out: BTreeSet<String>,
    pub left_out_folders: BTreeSet<String>,
    pub read_left_out: Vec<(TestCase, String, std::time::Instant)>,
    pub faults: Faults,
    pub pending_faults: Vec<MetFault>,
    pub tracer_fault: bool,
    pub launched: usize,
    pub stopped: usize,
    pub end: Option<cjin_runner::RunFault>,
    pub staged_runs: Vec<StagedRun>,
}
