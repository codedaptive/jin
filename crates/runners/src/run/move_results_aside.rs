//! `move_results_aside`: moving a results file into a folder: for a sealed run, an earlier one in its copy before the
//! run and the one it read out of the copy before the copy is removed, both into scratch (spec s10); and the last step
//! of `move_results_into_store`, into the folder it made in the store.
//!
//! No sibling unit tests: it moves real files, which a unit test may not. It is proved by `tests/run_check`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Moves the file at `results` into the folder `scratch`, made if missing, as `<prefix><its name>`. `Ok(None)` when
/// there is nothing at `results`, else the path it was moved to. When `scratch` is on another device than `results`,
/// the file is copied there and then removed.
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
