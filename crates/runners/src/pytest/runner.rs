//! `RUNNER`: the pytest runner's place in the seam (spec s10).
//!
//! No sibling unit tests: it holds no logic. The functions it names are proved by `pinning_files_tests.rs` (which
//! also reads the pins through the registry), `pytest_versions_tests.rs`, `pytest_version_probe_tests.rs`,
//! `pytest_probe_plan_tests.rs`, `pytest_read_tests.rs` and `failed_command_tests.rs`.

use super::broken_phrases::BROKEN_PHRASES;
use super::failed_command::failed_command;
use super::pinning_files::pinning_files;
use super::pytest_probe_plan::pytest_probe_plan;
use super::pytest_read::pytest_read;
use super::pytest_version_probe::pytest_version_probe;
use super::pytest_versions::pytest_versions;
use super::reach_unplaced::reach_unplaced;
use crate::runner::Runner;

/// A pytest check (`pytest`, `python -m pytest`, unittest through pytest). It names no tool that must be installed:
/// the run's own program is checked by `run_check`'s `missing_tool`, so a `python -m pytest` or
/// `.venv/bin/pytest` check needs no `pytest` on PATH. A run is read from its output (`pytest_read`).
pub(crate) const RUNNER: Runner = Runner {
    name: "pytest",
    pinning_files: pinning_files(),
    tools: &[],
    versions: Some(pytest_versions),
    version_probe: Some(pytest_version_probe),
    probe_plan: Some(pytest_probe_plan),
    read_run: Some(pytest_read),
    broken_phrases: BROKEN_PHRASES,
    results_file: false,
    named_command: Some(failed_command),
    reach_command: Some(|run, files, _folder, _at_top| failed_command(run, files)),
    reach_filter: None,
    reach_unplaced: reach_unplaced(),
    build_seconds: None,
    // what pytest reads to find its rootdir and config (pytest.ini, pyproject.toml, tox.ini, setup.cfg,
    // conftest.py, the __init__.py files up the tree) configures or is imported by the tests: each is an input.
    way_finding: None,
};
