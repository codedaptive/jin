//! `reproduce_measure_and_versions_in`: a check run again at a named commit, with the caller's cargo home.
//!
//! No sibling unit tests: it runs a real checkout through `reproduce_with_cargo_home`. It is proved by
//! `tests/run_check/reproduce.rs` and `tests/reproduce_rustup/main.rs`.

use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, MeasureNumber};

use super::reproduce_with_cargo_home::reproduce_with_cargo_home;
use crate::measure::MeasureRun;
use crate::run::Watch;

/// Runs `check` at `commit` in a clean checkout, as `reproduce_with_cargo_home` describes, and gives the measure run
/// and its tool versions. `CARGO_HOME` is kept when Jin's environment sets it, and is otherwise `cargo_home`: the
/// caller's folder, which the caller keeps between runs as cargo's download cache. runners never names that folder.
#[allow(clippy::too_many_arguments)] // `reproduce_measure_and_versions`' seven, and the cargo home
pub fn reproduce_measure_and_versions_in(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    commit: &str,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    cargo_home: &Path,
) -> (MeasureRun, BTreeMap<String, String>) {
    reproduce_with_cargo_home(check, numbers, repo_root, commit, log, scratch, watch, Some(cargo_home))
}
