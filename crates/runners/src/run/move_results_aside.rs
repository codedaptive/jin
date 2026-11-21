//! `move_results_aside`: moving a results file into the scratch folder: an earlier run's before a run (spec s10),
//! and a sealed run's out of its copy before the copy is removed.
//!
//! No sibling unit tests: it moves real files, which a unit test may not. It is proved by `tests/run_check`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Moves the file at `results` into `scratch` as `<prefix><its name>`. `Ok(None)` when there is nothing at
/// `results`, else the path it was moved to. When `scratch` is on another device than `results`, the file is
/// copied there and then removed.
pub(crate) fn move_results_aside(results: &Path, scratch: &Path, prefix: &str) -> io::Result<Option<PathBuf>> {
    match fs::symlink_metadata(results) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
        Ok(_) => {}
    }
    fs::create_dir_all(scratch)?;
    let name = results.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let aside = scratch.join(format!("{prefix}{name}"));
    match fs::rename(results, &aside) {
        Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
            fs::copy(results, &aside)?;
            fs::remove_file(results)?;
        }
        other => other?,
    }
    Ok(Some(aside))
}
