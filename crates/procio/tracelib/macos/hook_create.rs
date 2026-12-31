//! Only a successful creation proves the name was free.
use crate::record_read::record_access;
use crate::sys::AT_FDCWD;
use std::ffi::{c_char, c_int};

extern "C" {
    pub(crate) fn mkdir(path: *const c_char, mode: u16) -> c_int;
    pub(crate) fn mkdirat(fd: c_int, path: *const c_char, mode: u16) -> c_int;
    pub(crate) fn mkdtemp(path: *mut c_char) -> *mut c_char;
    pub(crate) fn mkstemp(path: *mut c_char) -> c_int;
}

/// Record the directory in the caller's working directory.
pub(crate) unsafe extern "C" fn hook_mkdir(path: *const c_char, mode: u16) -> c_int {
    // SAFETY: pass the caller's arguments unchanged to Darwin.
    let result = unsafe { mkdir(path, mode) };
    if result == 0 {
        record_access(b'C', AT_FDCWD, path);
    }
    result
}

/// Resolve a relative name against the directory descriptor that received it.
pub(crate) unsafe extern "C" fn hook_mkdirat(fd: c_int, path: *const c_char, mode: u16) -> c_int {
    // SAFETY: pass the caller's arguments unchanged to Darwin.
    let result = unsafe { mkdirat(fd, path, mode) };
    if result == 0 {
        record_access(b'C', fd, path);
    }
    result
}

/// libc can create a temporary directory without an interposable mkdir.
pub(crate) unsafe extern "C" fn hook_mkdtemp(path: *mut c_char) -> *mut c_char {
    // SAFETY: the caller supplies the writable template.
    let result = unsafe { mkdtemp(path) };
    if !result.is_null() {
        record_access(b'C', AT_FDCWD, result);
    }
    result
}

/// Record the final name after libc has replaced the template.
pub(crate) unsafe extern "C" fn hook_mkstemp(path: *mut c_char) -> c_int {
    // SAFETY: the caller supplies the writable template.
    let result = unsafe { mkstemp(path) };
    if result >= 0 {
        record_access(b'C', AT_FDCWD, path);
    }
    result
}
