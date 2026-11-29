//! `run_check_and_versions`: one run of a declared check and the tool versions it ran with.
//!
//! It starts programs, so it has no unit tests; tests/run_check/sealed_versions.rs and tests/run_check/flaky.rs prove
//! it, and tests/launchers runs it through yarn, bun, poetry, pipenv, pdm and hatch.

use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use super::run_check_and_versions_with::run_check_and_versions_with;
use super::{CheckRun, RunOptions, Watch};

/// Runs `check` as `run_check_and_versions_with` does, rerunning its failing tests once only for a whole run (no
/// `options.names`): a `--failed` or `--only` run is not rerun.
pub fn run_check_and_versions(
    check: &Check,
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
) -> (CheckRun, BTreeMap<String, String>) {
    run_check_and_versions_with(check, repo_root, log, scratch, watch, options, options.names.is_empty())
}
