//! `ReachCommand`: the runner's command for a set of test files Tessera named.
//!
//! No sibling unit tests: a type alias holds no logic.

use std::path::Path;

/// The check's `run` words narrowed to run the test files `files` names (paths relative to the check's folder, where
/// `run` starts); `None` when the runner cannot run that set, which includes a run that does not start the runner's
/// tool (`make test`, `env make go test`, `python script.py pytest`). `folder` is the check's folder, absolute, for a
/// runner that must read the package to know what a whole run holds (cargo); `at_top` is whether that folder is the
/// repository top.
pub(crate) type ReachCommand =
    fn(run: &[String], files: &[String], folder: &Path, at_top: bool) -> Option<Vec<String>>;
