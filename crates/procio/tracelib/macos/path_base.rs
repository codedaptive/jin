//! `path_base`: the folder a path given to a call is resolved against.

use std::ffi::{c_int, CStr};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

use crate::hook_open::open;
use crate::sys::{fcntl, AT_FDCWD, F_GETPATH, MAXPATHLEN, O_CLOEXEC, O_EVTONLY};

/// Empty for an absolute `path`; for a relative one, the current folder when `dirfd` is `AT_FDCWD`, else the folder
/// `dirfd` is open on. None when that folder cannot be read: the record is skipped.
pub(crate) fn path_base(dirfd: c_int, path: &CStr) -> Option<Vec<u8>> {
    if path.to_bytes().first() == Some(&b'/') {
        return Some(Vec::new());
    }
    // getcwd can call our stat and open hooks. Ask the kernel for the path of
    // a temporary descriptor instead, just as for an explicit directory fd.
    let cwd;
    let dirfd = if dirfd == AT_FDCWD {
        // SAFETY: the path is terminated and these flags need no mode argument.
        let fd = unsafe { open(c".".as_ptr(), O_EVTONLY | O_CLOEXEC) };
        if fd < 0 {
            return None;
        }
        // SAFETY: this call owns the newly opened descriptor.
        cwd = unsafe { OwnedFd::from_raw_fd(fd) };
        cwd.as_raw_fd()
    } else {
        dirfd
    };
    descriptor_path(dirfd)
}

/// The kernel resolves symlinks without calling back into the interposed stat hooks.
pub(crate) fn descriptor_path(dirfd: c_int) -> Option<Vec<u8>> {
    let mut buf = [0u8; MAXPATHLEN];
    // SAFETY: F_GETPATH writes at most MAXPATHLEN bytes, NUL-terminated, into `buf`, or fails on a bad descriptor.
    if unsafe { fcntl(dirfd, F_GETPATH, buf.as_mut_ptr()) } == -1 {
        return None;
    }
    CStr::from_bytes_until_nul(&buf).ok().map(|dir| dir.to_bytes().to_vec())
}
