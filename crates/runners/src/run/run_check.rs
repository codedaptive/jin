//! `run_check`: one run of a declared check, start to outcome (spec s8, s9, s10, s11), its program started by
//! procio's logged run; the run itself is `run_check_with`'s.
//!
//! No sibling unit tests: it starts real programs, which a unit test may not; it is proved by `tests/run_check`.

use std::path::Path;

use checks::Check;

use super::run_check_with::run_check_with;
use super::{CheckRun, RunOptions, Watch};

/// Runs `check` as `run_check_with` describes, its program started by `procio::run_logged`, so it inherits the whole
/// environment, its home included.
pub fn run_check(check: &Check, repo_root: &Path, log: &Path, scratch: &Path, watch: &Watch, options: &RunOptions) -> CheckRun {
    run_check_with(check, repo_root, log, scratch, watch, options, &procio::run_logged)
}
