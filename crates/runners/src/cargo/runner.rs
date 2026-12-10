//! `RUNNER`: the cargo runner's place in the seam (spec s10).
//!
//! No sibling unit tests: it holds no logic. Each function it names has its own tests, and
//! `run/exited_verdict_tests.rs`, `run/missing_tool_tests.rs`, `run/versions_from_tests.rs` and
//! `run/pinning_files_for_tests.rs` read it through the registry.

use super::broken_phrases::BROKEN_PHRASES;
use super::build_seconds::build_seconds;
use super::cargo_read::cargo_read;
use super::cargo_version_probe::cargo_version_probe;
use super::cargo_versions::cargo_versions;
use super::failed_command::failed_command;
use super::pinning_files::pinning_files;
use super::reach_command::reach_command;
use super::reach_unplaced::reach_unplaced;
use super::way_finding::way_finding;
use crate::runner::Runner;

/// A `cargo test` or `cargo nextest` check: its output is read, it needs `cargo`, and it records cargo's and rustc's
/// versions.
pub(crate) const RUNNER: Runner = Runner {
    name: "cargo",
    pinning_files: pinning_files(),
    tools: &["cargo"],
    versions: Some(cargo_versions),
    version_probe: Some(cargo_version_probe),
    probe_plan: None,
    read_run: Some(cargo_read),
    broken_phrases: BROKEN_PHRASES,
    results_file: false,
    named_command: Some(failed_command),
    reach_command: Some(reach_command),
    reach_filter: None,
    reach_unplaced: reach_unplaced(),
    build_seconds: Some(build_seconds),
    way_finding: Some(way_finding),
};
