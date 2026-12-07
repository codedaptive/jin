//! `run_measure_and_versions`: one run of a plain measure, with its named numbers, and the tool versions its run
//! records (a plain measure's declared tools; it has no runner).
//!
//! No unit tests: its run is `measure_and_versions_with`'s, which says what proves it.

use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, MeasureNumber};

use super::{measure_and_versions_with, MeasureRun};
use crate::run::{RunOptions, Watch};

/// Runs `check` as `run_measure_with` does, a check of another kind having its failing tests rerun once only for a
/// whole run (no `options.names`) and a measure never, its program started by `procio::run_logged`, and gives its
/// tool versions (spec s7, the receipt's `tools`), asked just before the program starts, in the folder and with the
/// environment the run uses: inside the sealed copy for a sealed run, else under `repo_root`. A check gets its
/// runner's versions (cargo: `cargo` and `rustc`) and its declared `tools`' versions, so a `measure` check, which has
/// no runner, gets its declared tools'. A run that never starts gives an empty map. The package paths the after-run
/// hash rereads are resolved from the before read; `run_measure_and_versions_from` takes them with it.
pub fn run_measure_and_versions(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
) -> (MeasureRun, BTreeMap<String, String>) {
    measure_and_versions_with(check, numbers, repo_root, log, scratch, watch, options, None)
}
