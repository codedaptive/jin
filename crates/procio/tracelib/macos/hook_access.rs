//! The hooks for `access` and `faccessat`.

use std::ffi::{c_char, c_int};

use crate::record_read::record_read;
use crate::sys::AT_FDCWD;

extern "C" {
    pub(crate) fn access(path: *const c_char, mode: c_int) -> c_int;
    pub(crate) fn faccessat(fd: c_int, path: *const c_char, mode: c_int, flag: c_int) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_access(path: *const c_char, mode: c_int) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made.
    let result = unsafe { access(path, mode) };
    record_read(AT_FDCWD, path);
    result
}

pub(crate) unsafe extern "C" fn hook_faccessat(fd: c_int, path: *const c_char, mode: c_int, flag: c_int) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made.
    let result = unsafe { faccessat(fd, path, mode, flag) };
    record_read(fd, path);
    result
}
