//! `RUNNER`: the vitest runner's place in the seam (spec s10).
//!
//! No sibling unit tests: it holds no logic. Each function it names has its own tests (`vitest_read`: those of the
//! functions it joins), and `tests/run_check/vitest.rs` reads it through the registry.

use super::broken_phrases::BROKEN_PHRASES;
use super::failed_command::failed_command;
use super::pinning_files::pinning_files;
use super::reach_command::reach_command;
use super::reach_unplaced::reach_unplaced;
use super::read_times::read_times;
use super::vitest_probe_plan::vitest_probe_plan;
use super::vitest_read::vitest_read;
use super::vitest_version_probe::vitest_version_probe;
use super::vitest_versions::vitest_versions;
use crate::runner::Runner;

/// A vitest check: its output is read, it needs `node`, and it records node's and vitest's versions. vitest is a node
/// program that usually runs from `node_modules` through npx, pnpm, yarn or node, so vitest itself is never looked up
/// on the process PATH: it is asked through the program the run starts (on Windows, for yarn, the first `vitest` found
/// under PATHEXT in the bin folders yarn puts first), and where Jin cannot tell which vitest runs it is recorded
/// `(unreadable)` (`vitest_probe_plan`).
pub(crate) const RUNNER: Runner = Runner {
    name: "vitest",
    pinning_files: pinning_files(),
    tools: &["node"],
    versions: Some(vitest_versions),
    version_probe: Some(vitest_version_probe),
    probe_plan: Some(vitest_probe_plan),
    read_run: Some(vitest_read),
    broken_phrases: BROKEN_PHRASES,
    results_file: false,
    named_command: Some(failed_command),
    reach_command: Some(reach_command),
    reach_filter: None,
    reach_unplaced: reach_unplaced(),
    build_seconds: None,
    // its config and workspace files (vitest or vite config, a workspace file and each project's config,
    // package.json, tsconfig) set how tests are found and transformed; which are only way-finding is unsure.
    way_finding: None,
    read_times: Some(|log, _| read_times(log)),
};
