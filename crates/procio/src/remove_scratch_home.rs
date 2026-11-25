//! `remove_scratch_home`: remove a clean run's scratch home and everything in it.
//!
//! No sibling unit tests: it removes real folders, which a unit test may not. It is proved by the integration tests
//! in `tests/run_clean_home.rs`.

use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Removes `home` and everything under it. A program may leave entries that stop a plain removal; then the tree is
/// opened up and the removal is tried again. On unix that is folders it took the write or search permission from
/// (tool caches often do): every real folder in the tree is given u+rwx. On Windows it is read-only entries, which
/// Windows will not delete: the read-only attribute is cleared on every real file and folder. The walk never
/// follows a symbolic link, so it changes nothing outside the home.
pub(crate) fn remove_scratch_home(home: &Path) -> io::Result<()> {
    if fs::remove_dir_all(home).is_ok() {
        return Ok(());
    }
    open_tree(home)?;
    fs::remove_dir_all(home)
}

/// Opens `folder` and every real entry under it as `remove_scratch_home` says, reading each folder's entries only
/// after opening it.
// `set_readonly(false)` makes a file world-writable on unix, which clippy warns of; it runs only on Windows, where
// it clears the read-only attribute and nothing more.
#[cfg_attr(windows, allow(clippy::permissions_set_readonly_false))]
fn open_tree(folder: &Path) -> io::Result<()> {
    let mut permissions = fs::symlink_metadata(folder)?.permissions();
    #[cfg(unix)]
    permissions.set_mode(permissions.mode() | 0o700);
    #[cfg(windows)]
    permissions.set_readonly(false);
    fs::set_permissions(folder, permissions)?;
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let metadata = fs::symlink_metadata(&path)?;
        if metadata.is_dir() {
            open_tree(&path)?;
            continue;
        }
        // Windows only: a read-only file blocks its own removal there, while on unix a file's mode does not.
        #[cfg(windows)]
        if metadata.is_file() {
            let mut permissions = metadata.permissions();
            permissions.set_readonly(false);
            fs::set_permissions(&path, permissions)?;
        }
    }
    Ok(())
}
