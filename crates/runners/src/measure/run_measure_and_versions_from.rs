//! `run_measure_and_versions_from`: `run_measure_and_versions` from a before read the caller made, with the package
//! paths it was hashed with.
//!
//! No unit tests: its run is `measure_and_versions_with`'s, which says what proves it.

use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, MeasureNumber};

use super::{measure_and_versions_with, MeasureRun};
use crate::cover::CoveredCode;
use crate::run::{RunOptions, Watch};

/// Runs `check` as `run_measure_and_versions` does, a check of another kind having its failing tests rerun once only
/// for a whole run (no `options.names`) and a measure never, its program started by `procio::run_logged`, and gives
/// the tool versions it asks just before the program starts, with `before` as the run's before read and package.
///
/// `options.before` is not read: the pair's covered code replaces it. The pair is the one
/// `cover::covered_code_and_package_in` returns, so the package paths never travel without the covered code they
/// were hashed with. The run resolves no package of its own, and the after-run hash rereads exactly those paths
/// (spec s8 item 3).
#[allow(clippy::too_many_arguments)] // the before pair is a parameter of its own, beside `options`
pub fn run_measure_and_versions_from(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
    before: (CoveredCode, Vec<String>),
) -> (MeasureRun, BTreeMap<String, String>) {
    let (covered, package) = before;
    let options = RunOptions {
        names: options.names.clone(),
        sealed: options.sealed,
        last_tests: options.last_tests.clone(),
        before: Some(covered),
    };
    measure_and_versions_with(check, numbers, repo_root, log, scratch, watch, &options, Some(&package))
}
