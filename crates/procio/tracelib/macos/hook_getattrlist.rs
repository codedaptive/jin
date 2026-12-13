//! The hook for `getattrlist`, which asks about a path's attributes (Finder-style metadata, used by some tools in
//! place of stat).

use std::ffi::{c_char, c_int, c_uint, c_void};

use crate::record_read::record_access;
use crate::sys::AT_FDCWD;

extern "C" {
    pub(crate) fn getattrlist(
        path: *const c_char, list: *mut c_void, buf: *mut c_void, size: usize, options: c_uint,
    ) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_getattrlist(
    path: *const c_char, list: *mut c_void, buf: *mut c_void, size: usize, options: c_uint,
) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made.
    let result = unsafe { getattrlist(path, list, buf, size, options) };
    record_access(b'T', AT_FDCWD, path);
    result
}
