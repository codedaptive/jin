//! `executable_path`: the path this process's program was started from.

use std::ffi::CStr;

use crate::sys::{_NSGetExecutablePath, MAXPATHLEN};

/// The executable's path as `_NSGetExecutablePath` gives it, or None when it does not fit or cannot be read.
pub(crate) fn executable_path() -> Option<Vec<u8>> {
    let mut buf = [0u8; MAXPATHLEN + 1];
    let mut size = buf.len() as u32;
    // SAFETY: `buf` holds `size` bytes; the call writes a NUL-terminated path within them or returns -1.
    if unsafe { _NSGetExecutablePath(buf.as_mut_ptr().cast(), &mut size) } != 0 {
        return None;
    }
    CStr::from_bytes_until_nul(&buf).ok().map(|path| path.to_bytes().to_vec())
}
