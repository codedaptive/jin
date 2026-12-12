//! `RUNNER`: the junit runner's place in the seam (spec s10).
//!
//! No sibling unit tests: it holds no logic. `run/exited_verdict_tests.rs` and `tests/run_check` read it through the
//! registry.

use super::junit_read::junit_read;
use super::read_times::read_times;
use crate::runner::Runner;

/// A check whose results are a JUnit XML file: that file is read, moved aside before the run; it pins nothing and
/// records no tool versions.
pub(crate) const RUNNER: Runner = Runner {
    name: "junit",
    pinning_files: &[],
    tools: &[],
    versions: None,
    version_probe: None,
    probe_plan: None,
    read_run: Some(junit_read),
    broken_phrases: &[],
    results_file: true,
    named_command: None,
    reach_command: None,
    reach_filter: None,
    reach_unplaced: &[],
    build_seconds: None,
    // the runner reads a results file; the tool is whatever the check's command runs, so it knows of
    // nothing that tool reads only to find its way.
    way_finding: None,
    read_times: Some(|_, results| results.map_or_else(Vec::new, read_times)),
};
