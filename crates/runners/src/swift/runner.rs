//! `RUNNER`: the swift runner's place in the seam (spec s10).
//!
//! No sibling unit tests: it holds no logic. Each function it names has its own tests, and the zone test
//! `tests/run_check/swift.rs` reads it through the registry.

use super::broken_phrases::BROKEN_PHRASES;
use super::build_seconds::build_seconds;
use super::filter_command::filter_command;
use super::pinning_files::pinning_files;
use super::read_times::read_times;
use super::swift_read::swift_read;
use super::swift_versions::swift_versions;
use crate::runner::Runner;

/// A `swift test` check: its output is read, it needs `swift`, and it records swift's version, asked with
/// `swift --version`.
pub(crate) const RUNNER: Runner = Runner {
    name: "swift",
    pinning_files: pinning_files(),
    tools: &["swift"],
    versions: Some(swift_versions),
    version_probe: None,
    probe_plan: None,
    read_run: Some(swift_read),
    broken_phrases: BROKEN_PHRASES,
    results_file: false,
    named_command: Some(filter_command),
    reach_command: None,
    reach_filter: None,
    reach_unplaced: &[],
    build_seconds: Some(build_seconds),
    // SwiftPM reads Package.swift, Package.resolved and the manifests of the local packages it depends on;
    // each of those shapes the build, so none is only way-finding.
    way_finding: None,
    read_times: Some(|log, _| read_times(log)),
};
