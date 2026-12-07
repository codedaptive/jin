//! `measure_and_versions_with`: one run of a plain measure and the tool versions it asked, the part
//! `run_measure_and_versions` and `run_measure_and_versions_from` share.
//!
//! It starts programs, so it has no unit tests; tests/run_check/measure.rs and tests/run_check/package_stood_still.rs
//! prove it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, MeasureNumber};

use super::{run_measure_with, MeasureRun};
use crate::run::{versions_for, RunOptions, Watch};

/// Runs `check` as `run_measure_with` does with the package paths `package` when given, a check of another kind
/// having its failing tests rerun once only for a whole run (no `options.names`) and a measure never, its program
/// started by `procio::run_logged`, and gives the tool versions `versions_for` asks just before the program starts.
/// A run that never starts gives an empty map.
#[allow(clippy::too_many_arguments)] // both callers pass the run's own paths, watch and options, and `package`
pub(crate) fn measure_and_versions_with(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
    package: Option<&[String]>,
) -> (MeasureRun, BTreeMap<String, String>) {
    let versions = RefCell::new(BTreeMap::new());
    let rerun = options.names.is_empty();
    let run = run_measure_with(check, numbers, repo_root, log, scratch, watch, options, package, rerun, &|spec| {
        *versions.borrow_mut() = versions_for(check, &spec.cmd, true);
        procio::run_logged(spec)
    });
    (run, versions.into_inner())
}
