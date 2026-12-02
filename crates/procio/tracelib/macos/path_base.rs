//! `path_base`: the folder a path given to a call is resolved against.

use std::env;
use std::ffi::{c_int, CStr};
use std::os::unix::ffi::OsStringExt;

use crate::sys::{fcntl, AT_FDCWD, F_GETPATH, MAXPATHLEN};

/// Empty for an absolute `path`; for a relative one, the current folder when `dirfd` is `AT_FDCWD`, else the folder
/// `dirfd` is open on. None when that folder cannot be read: the record is skipped.
pub(crate) fn path_base(dirfd: c_int, path: &CStr) -> Option<Vec<u8>> {
    if path.to_bytes().first() == Some(&b'/') {
        return Some(Vec::new());
    }
    if dirfd == AT_FDCWD {
        return env::current_dir().ok().map(|dir| dir.into_os_string().into_vec());
    }
    let mut buf = [0u8; MAXPATHLEN];
    // SAFETY: F_GETPATH writes at most MAXPATHLEN bytes, NUL-terminated, into `buf`, or fails on a bad descriptor.
    if unsafe { fcntl(dirfd, F_GETPATH, buf.as_mut_ptr()) } == -1 {
        return None;
    }
    CStr::from_bytes_until_nul(&buf).ok().map(|dir| dir.to_bytes().to_vec())
}
