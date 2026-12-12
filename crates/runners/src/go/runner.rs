//! `RUNNER`: the go runner's place in the seam (spec s10).
//!
//! No sibling unit tests: it holds no logic. Each function it names has its own tests, and the zone test
//! `tests/run_check/go.rs` reads it through the registry.

use super::broken_phrases::BROKEN_PHRASES;
use super::go_read::go_read;
use super::go_version_probe::go_version_probe;
use super::go_versions::go_versions;
use super::named_command::named_command;
use super::pinning_files::pinning_files;
use super::reach_command::reach_command;
use super::reach_unplaced::reach_unplaced;
use super::read_times::read_times;
use crate::runner::Runner;

/// A `go test` check: its output is read, plain or `-json`, it needs `go`, and it records go's version.
pub(crate) const RUNNER: Runner = Runner {
    name: "go",
    pinning_files: pinning_files(),
    tools: &["go"],
    versions: Some(go_versions),
    version_probe: Some(go_version_probe),
    probe_plan: None,
    read_run: Some(go_read),
    broken_phrases: BROKEN_PHRASES,
    results_file: false,
    named_command: Some(named_command),
    reach_command: Some(reach_command),
    reach_filter: None,
    reach_unplaced: reach_unplaced(),
    build_seconds: None,
    // with a go.work, go reads every used module's go.mod, and their requirements take part in version
    // selection for the tested module, so they are inputs, not only way-finding.
    way_finding: None,
    read_times: Some(|log, _| read_times(log)),
};
