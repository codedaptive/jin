use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub fn remove_scratch_home(home: &Path) -> io::Result<()> {
    if fs::remove_dir_all(home).is_ok() {
        return Ok(());
    }
    open_tree(home)?;
    fs::remove_dir_all(home)
}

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
        #[cfg(windows)]
        if metadata.is_file() {
            let mut permissions = metadata.permissions();
            permissions.set_readonly(false);
            fs::set_permissions(&path, permissions)?;
        }
    }
    Ok(())
}
