use std::fs::{self, File};
use std::io;
use std::path::Path;

use super::temp_path;

/// Puts at `target`, whole or not at all, what `write` writes into a temporary file in `scratch_dir` (the store's
/// `tmp/`, on the same filesystem so the rename is atomic): the file is synced to disk, then renamed onto `target`,
/// whose parent is made if missing. When `write`, the sync or the rename fails, the temporary file is removed and
/// `target` is left as it was. The temporary file is named by `temp_path`, so `open_store` can tell a dead writer's
/// leftovers from a live writer's file.
pub(crate) fn write_atomic_with(
    target: &Path,
    scratch_dir: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir_all(scratch_dir)?;
    let temp = temp_path(scratch_dir);
    let written = write_synced(&temp, write).and_then(|()| fs::rename(&temp, target));
    if written.is_err() {
        // The write already failed; a temporary file that cannot be removed now goes at the first `open_store` after this process ends.
        let _ = fs::remove_file(&temp);
    }
    written
}

fn write_synced(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut file = File::create(path)?;
    write(&mut file)?;
    file.sync_all()
}
