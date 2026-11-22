//! `run_check_and_versions`: one run of a declared check and the tool versions it ran with.
//!
//! It starts programs, so it has no unit tests; tests/run_check/sealed_versions.rs proves it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use checks::Check;

use super::run_check_with::run_check_with;
use super::versions_for::versions_for;
use super::{CheckRun, RunOptions, Watch};

/// Runs `check` as `run_check_with` describes, its program started by `procio::run_logged`, so it inherits the
/// whole environment, its home included, and gives its tool versions (spec s7, the receipt's `tools`), asked just
/// before the program starts, in the folder and with the environment the run uses: the check's folder in the sealed
/// copy for a sealed run, while the copy still exists, else under `repo_root`. The run's command serves as the
/// probe's base because a runner's narrowing to named tests and its reporting flag keep the program and a leading
/// `+<toolchain>`, the words a version probe reads, and change only words after them. A run that never starts (a
/// missing tool, no runner, the covered code unreadable, the copy not made, no results file) gives an empty map.
pub fn run_check_and_versions(
    check: &Check,
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
) -> (CheckRun, BTreeMap<String, String>) {
    let versions = RefCell::new(BTreeMap::new());
    let run = run_check_with(check, repo_root, log, scratch, watch, options, &|spec| {
        *versions.borrow_mut() = versions_for(check, &spec.cmd);
        procio::run_logged(spec)
    });
    (run, versions.into_inner())
}
