use std::ffi::OsStr;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::path_base::descriptor_path;
use crate::system_protects::system_protects;
use crate::under_protected_folder::under_protected_folder;

pub(crate) fn protected(program: &Path) -> bool {
    let Ok(file) = File::open(program) else { return false };
    if !file.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0) {
        return false;
    }
    under_protected_folder(program) || descriptor_path(file.as_raw_fd()).is_some_and(|bytes| {
        let real = Path::new(OsStr::from_bytes(&bytes));
        under_protected_folder(real) || system_protects(real)
    })
}
