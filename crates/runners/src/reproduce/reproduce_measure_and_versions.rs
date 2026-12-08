//! `reproduce_measure_and_versions`: a check run again at a named commit, with no cargo home of the caller's.
//!
//! No sibling unit tests: it runs a real checkout through `reproduce_with_cargo_home`. It is proved by
//! `tests/run_check/reproduce.rs` and `tests/reproduce_rustup/main.rs`.

use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, MeasureNumber};

use super::reproduce_with_cargo_home::reproduce_with_cargo_home;
use crate::measure::MeasureRun;
use crate::run::Watch;

/// As `reproduce_measure_and_versions_in`, except that `CARGO_HOME` is kept when Jin's environment sets it and is
/// otherwise unset, so cargo's home is the run's scratch home.
pub fn reproduce_measure_and_versions(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    commit: &str,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
) -> (MeasureRun, BTreeMap<String, String>) {
    reproduce_with_cargo_home(check, numbers, repo_root, commit, log, scratch, watch, None)
}
