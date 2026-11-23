//! `reproduce_measure`: a plain measure run again at a named commit in a clean checkout, with the named numbers it
//! printed (spec s14, s15): `reproduce_measure_and_versions`'s run, with the versions dropped.
//!
//! No sibling unit tests: it runs git and the measure, and removes real folders, which a unit test may not. It is
//! proved by `tests/run_check/reproduce.rs`.

use std::path::Path;

use checks::{Check, MeasureNumber};

use super::reproduce_measure_and_versions::reproduce_measure_and_versions;
use crate::measure::MeasureRun;
use crate::run::Watch;

/// Runs `check` at `commit` of the repository at `repo_root` as `reproduce_measure_and_versions` does, and gives the
/// run and the `numbers` it names. The version probes still run; their result is dropped.
pub fn reproduce_measure(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    commit: &str,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
) -> MeasureRun {
    reproduce_measure_and_versions(check, numbers, repo_root, commit, log, scratch, watch).0
}
