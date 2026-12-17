//! sys: the libSystem calls and constants the library uses itself and does not interpose.

use std::ffi::{c_char, c_int};

extern "C" {
    /// This thread's errno.
    pub(crate) fn __error() -> *mut c_int;
    pub(crate) fn unlink(path: *const c_char) -> c_int;
    pub(crate) fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
    pub(crate) fn _NSGetExecutablePath(buf: *mut c_char, size: *mut u32) -> c_int;
}

/// Darwin refuses the launch before running either image.
pub(crate) const EPERM: c_int = 1;

/// Open a directory without requesting read access and close it across exec.
pub(crate) const O_EVTONLY: c_int = 0x8000;
pub(crate) const O_CLOEXEC: c_int = 0x01000000;
/// `dirfd` meaning the current folder for the *at calls.
pub(crate) const AT_FDCWD: c_int = -2;
/// `fcntl` command writing the path of a descriptor's file into a `MAXPATHLEN` buffer.
pub(crate) const F_GETPATH: c_int = 50;
pub(crate) const MAXPATHLEN: usize = 1024;
