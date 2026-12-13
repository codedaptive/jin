//! The hooks for `access` and `faccessat`.

use std::ffi::{c_char, c_int};

use crate::record_read::record_access;
use crate::sys::AT_FDCWD;

extern "C" {
    pub(crate) fn access(path: *const c_char, mode: c_int) -> c_int;
    pub(crate) fn faccessat(fd: c_int, path: *const c_char, mode: c_int, flag: c_int) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_access(path: *const c_char, mode: c_int) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made.
    let result = unsafe { access(path, mode) };
    record_access(b'T', AT_FDCWD, path);
    result
}

pub(crate) unsafe extern "C" fn hook_faccessat(fd: c_int, path: *const c_char, mode: c_int, flag: c_int) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made.
    let result = unsafe { faccessat(fd, path, mode, flag) };
    record_access(b'T', fd, path);
    result
}
