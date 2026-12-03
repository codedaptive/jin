//! `move_results_into_store`: moving an earlier results file into the repository's store before a run in the working
//! folder (spec s10; spec s8, "A learning run"), where it is kept: no run removes it (spec s10 leaves that to
//! `ccjin clean`, by its age).
//!
//! No sibling unit tests: it moves real files, which a unit test may not. It is proved by `tests/run_check`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::move_results_aside::move_results_aside;

/// The store's folder at the repository's top; its layout constants are receipts-private, so the two names are
/// spelled here.
const STORE: &str = ".jin";
/// The folder in the store that keeps moved results files, one folder per move.
const MOVED: &str = "moved-results";

/// Moves the file at `results` into a new folder under `<repo_root>/.jin/moved-results/`, named by the move time in
/// milliseconds since the Unix epoch (`<millis>-1`, `<millis>-2`, ... when that folder already exists, so a kept file
/// is never overwritten), keeping its name. `Ok(None)`, with no folder made, when there is nothing at `results`;
/// else the path it was moved to. `moved-results/` holds a `.gitignore` of `*` so git does not see the kept files,
/// written here because `ccjin learn` opens no store and `.jin/.gitignore` may not exist.
pub(crate) fn move_results_into_store(results: &Path, repo_root: &Path) -> io::Result<Option<PathBuf>> {
    match fs::symlink_metadata(results) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
        Ok(_) => {}
    }
    let moved = repo_root.join(STORE).join(MOVED);
    fs::create_dir_all(&moved)?;
    let ignore = moved.join(".gitignore");
    if fs::read(&ignore).ok().as_deref() != Some(b"*\n".as_slice()) {
        fs::write(&ignore, "*\n")?;
    }
    let folder = new_folder(&moved)?;
    move_results_aside(results, &folder, "")
}

/// Makes a folder in `moved` named by the time now in milliseconds, suffixed `-1`, `-2`, ... past any that exist.
fn new_folder(moved: &Path) -> io::Result<PathBuf> {
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis());
    let mut suffix = 0u32;
    loop {
        let name = if suffix == 0 { millis.to_string() } else { format!("{millis}-{suffix}") };
        let folder = moved.join(name);
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => suffix += 1,
            Err(error) => return Err(error),
        }
    }
}
