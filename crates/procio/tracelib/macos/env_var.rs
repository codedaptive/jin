use std::ffi::{c_char, CStr, OsStr, OsString};
use std::os::unix::ffi::OsStrExt;

extern "C" {
    fn getenv(name: *const c_char) -> *mut c_char;
}

pub(crate) fn env_var(name: &CStr) -> Option<OsString> {
    // SAFETY: name is NUL-terminated and valid throughout the call.
    let value = unsafe { getenv(name.as_ptr()) };
    if value.is_null() {
        return None;
    }
    // SAFETY: getenv returns a NUL-terminated value. Copy it before any further environment call.
    Some(OsStr::from_bytes(unsafe { CStr::from_ptr(value) }.to_bytes()).to_owned())
}
