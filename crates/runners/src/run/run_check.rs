//! `run_check`: one run of a declared check, start to outcome (spec s8, s9, s10, s11): `run_check_and_versions`'s
//! run, without the versions.
//!
//! No sibling unit tests: it starts real programs, which a unit test may not; it is proved by `tests/run_check`.

use std::path::Path;

use checks::Check;

use super::run_check_and_versions::run_check_and_versions;
use super::{CheckRun, RunOptions, Watch};

/// Runs `check` as `run_check_and_versions` does and gives the run alone.
pub fn run_check(check: &Check, repo_root: &Path, log: &Path, scratch: &Path, watch: &Watch, options: &RunOptions) -> CheckRun {
    run_check_and_versions(check, repo_root, log, scratch, watch, options).0
}
