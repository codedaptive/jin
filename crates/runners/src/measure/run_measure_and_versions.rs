//! `run_measure_and_versions`: one run of a plain measure, with its named numbers, and the tool versions its run
//! records (a plain measure's declared tools; it has no runner).
//!
//! It starts programs, so it has no unit tests; tests/run_check/measure.rs proves it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, MeasureNumber};

use super::{run_measure_with, MeasureRun};
use crate::run::{versions_for, RunOptions, Watch};

/// Runs `check` as `run_measure_with` does, a check of another kind having its failing tests rerun once only for a
/// whole run (no `options.names`) and a measure never, its program started by `procio::run_logged`, and gives its
/// tool versions (spec s7, the receipt's `tools`), asked just before the program starts, in the folder and with the
/// environment the run uses: inside the sealed copy for a sealed run, else under `repo_root`. A check gets its runner's versions
/// (cargo: `cargo` and `rustc`) and its declared `tools`' versions, so a `measure` check, which has no runner, gets
/// its declared tools'. A run that never starts gives an empty map.
pub fn run_measure_and_versions(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
) -> (MeasureRun, BTreeMap<String, String>) {
    let versions = RefCell::new(BTreeMap::new());
    let rerun = options.names.is_empty();
    let run = run_measure_with(check, numbers, repo_root, log, scratch, watch, options, rerun, &|spec| {
        *versions.borrow_mut() = versions_for(check, &spec.cmd, true);
        procio::run_logged(spec)
    });
    (run, versions.into_inner())
}
