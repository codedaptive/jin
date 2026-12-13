//! The hooks for `stat`, `lstat` and `fstatat`. x86_64 binds their 64-bit-inode names; arm64 has only the plain ones.

use std::ffi::{c_char, c_int, c_void};

use crate::record_read::record_access;
use crate::sys::AT_FDCWD;

extern "C" {
    #[cfg_attr(target_arch = "x86_64", link_name = "stat$INODE64")]
    pub(crate) fn stat(path: *const c_char, buf: *mut c_void) -> c_int;
    #[cfg_attr(target_arch = "x86_64", link_name = "lstat$INODE64")]
    pub(crate) fn lstat(path: *const c_char, buf: *mut c_void) -> c_int;
    #[cfg_attr(target_arch = "x86_64", link_name = "fstatat$INODE64")]
    pub(crate) fn fstatat(fd: c_int, path: *const c_char, buf: *mut c_void, flag: c_int) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_stat(path: *const c_char, buf: *mut c_void) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made.
    let result = unsafe { stat(path, buf) };
    record_access(b'T', AT_FDCWD, path);
    result
}

pub(crate) unsafe extern "C" fn hook_lstat(path: *const c_char, buf: *mut c_void) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made.
    let result = unsafe { lstat(path, buf) };
    record_access(b'T', AT_FDCWD, path);
    result
}

pub(crate) unsafe extern "C" fn hook_fstatat(fd: c_int, path: *const c_char, buf: *mut c_void, flag: c_int) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made.
    let result = unsafe { fstatat(fd, path, buf, flag) };
    record_access(b'T', fd, path);
    result
}
