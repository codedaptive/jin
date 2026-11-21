//! `remove_scratch_home`: remove a clean run's scratch home and everything in it.
//!
//! No sibling unit tests: it removes real folders, which a unit test may not. It is proved by the integration tests
//! in `tests/run_clean_home.rs`.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Removes `home` and everything under it. A program may leave folders it took the write or search permission from
/// (tool caches often do), which stops a plain removal; then every real folder in the tree is given u+rwx and the
/// removal is tried again. The walk never follows a symbolic link, so it changes nothing outside the home.
pub(crate) fn remove_scratch_home(home: &Path) -> io::Result<()> {
    if fs::remove_dir_all(home).is_ok() {
        return Ok(());
    }
    open_folders(home)?;
    fs::remove_dir_all(home)
}

/// Gives `folder` and every real folder under it u+rwx, reading each one's entries only after opening it.
fn open_folders(folder: &Path) -> io::Result<()> {
    let mut permissions = fs::symlink_metadata(folder)?.permissions();
    permissions.set_mode(permissions.mode() | 0o700);
    fs::set_permissions(folder, permissions)?;
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if fs::symlink_metadata(&path)?.is_dir() {
            open_folders(&path)?;
        }
    }
    Ok(())
}
