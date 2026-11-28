//! `run_reach_and_versions`: one reach run of a declared check, narrowed to the test files Tessera named, and the
//! tool versions it ran with (spec s13 `--reach`).
//!
//! It starts programs, so it has no sibling unit tests; tests/run_check/reach.rs proves it.

use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use super::reach_command::reach_command;
use crate::run::{run_check_and_versions_with, CheckRun, RunOptions, Watch};

/// Runs `check` narrowed to the test files `files` names (`reach_command`) through `run_check_and_versions_with`: the
/// same path, watch, limit, reader, reporting flag (pytest's `-v` and the like), cover and verdict as a whole run, with
/// `options` but no named tests and no last list; its failing tests are never rerun. None, and nothing is started,
/// when `reach_command` gives None: the runner cannot run that set, so cli runs the check whole. The run's `missing`
/// is always empty: a reach run computes no missing tests, since the base receipt holds the full list. Its entries
/// are the reach run's tests, which the caller turns into the reach receipt's test part as for any run.
pub fn run_reach_and_versions(
    check: &Check,
    files: &[String],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
) -> Option<(CheckRun, BTreeMap<String, String>)> {
    let run = reach_command(check, files, repo_root)?;
    Some(run_check_and_versions_with(
        &Check { run, ..check.clone() },
        repo_root,
        log,
        scratch,
        watch,
        &RunOptions { names: Vec::new(), last_tests: None, ..options.clone() },
        false,
    ))
}
