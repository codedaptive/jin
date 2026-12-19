use std::{fs, io, path::Path};

pub fn clone_folder(from: &Path, into: &Path, skip: &[&str]) -> io::Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if skip.iter().any(|&excluded| name == excluded) {
            continue;
        }
        let destination = into.join(name);
        #[cfg(target_os = "macos")]
        if cloned(&entry.path(), &destination)? {
            continue;
        }
        copy_entry(&entry.path(), &destination)?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn cloned(from: &Path, into: &Path) -> io::Result<bool> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};

    const CLONE_NOFOLLOW: u32 = 0x0001;
    let source = CString::new(from.as_os_str().as_bytes())?;
    let destination = CString::new(into.as_os_str().as_bytes())?;
    if unsafe { libc::clonefile(source.as_ptr(), destination.as_ptr(), CLONE_NOFOLLOW) } == 0 {
        return Ok(true);
    }
    let error = io::Error::last_os_error();
    if error.kind() == io::ErrorKind::AlreadyExists {
        return Err(error);
    }
    Ok(false)
}

fn copy_entry(from: &Path, into: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(from)?;
    if metadata.is_symlink() {
        let target = fs::read_link(from)?;
        #[cfg(unix)]
        return std::os::unix::fs::symlink(target, into);
        #[cfg(windows)]
        {
            use std::os::windows::fs::{symlink_dir, symlink_file, FileTypeExt};
            if metadata.file_type().is_symlink_dir() {
                return symlink_dir(target, into);
            }
            return symlink_file(target, into);
        }
    }
    if metadata.is_dir() {
        fs::create_dir(into)?;
        for child in fs::read_dir(from)? {
            let child = child?;
            copy_entry(&child.path(), &into.join(child.file_name()))?;
        }
        return Ok(());
    }
    let file = fs::File::create_new(into)?;
    fs::copy(from, into)?;
    file.set_modified(metadata.modified()?)
}

#[cfg(test)]
#[path = "clone_folder_tests.rs"]
mod tests;
