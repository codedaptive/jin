//! `results_path`: where a results-file check's run writes its results file, cleared of an earlier one (spec s10).
//!
//! No sibling unit tests: it moves real files, which a unit test may not. It is proved by `tests/run_check`.

use std::path::{Path, PathBuf};

use checks::Check;

use super::move_results_aside::move_results_aside;
use super::move_results_into_store::move_results_into_store;
use super::reader::Reader;

/// For a check whose runner reads a results file (junit), where that file is under `root`, with any earlier one
/// moved out of the way first, and where that earlier file was moved in the store; `(None, None)` for other readers.
/// With `store` (`Some(repo)`), the earlier file is moved into that repository's store, under `.jin/moved-results/`
/// (`move_results_into_store`), and the second value is its new path, `None` when there was no earlier file; without
/// it, into `scratch` as `before-run-<name>`, and the second value is `None`. The reason when the check names no file
/// or the earlier one cannot be moved.
/// `check.results` is already repository-relative (checks resolves it from the check file's folder), so it is joined
/// to `root`, the repository or a sealed run's copy of it.
pub(crate) fn results_path(
    check: &Check,
    reader: Reader,
    root: &Path,
    scratch: &Path,
    store: Option<&Path>,
) -> Result<(Option<PathBuf>, Option<PathBuf>), String> {
    if !reader.runner().is_some_and(|runner| runner.results_file) {
        return Ok((None, None));
    }
    let results = check.results.as_ref().ok_or("the junit check names no results file")?;
    let path = root.join(results);
    let moved = match store {
        Some(repo) => move_results_into_store(&path, repo)
            .map_err(|error| format!("could not move the earlier results file into the store: {error}"))?,
        None => {
            move_results_aside(&path, scratch, "before-run-")
                .map_err(|error| format!("could not move the earlier results file aside: {error}"))?;
            None
        }
    };
    Ok((Some(path), moved))
}
