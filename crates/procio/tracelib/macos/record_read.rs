use std::ffi::{c_char, c_int, CStr};

use crate::config::current_config;
use crate::path_base::path_base;
use crate::quietly::quietly;
use crate::write_read::write_read;

pub(crate) fn record_access(kind: u8, dirfd: c_int, path: *const c_char) {
    quietly(|| {
        let Some(config) = current_config() else { return };
        if path.is_null() {
            return;
        }
        // SAFETY: a non-null path given to a path call is a NUL-terminated string, alive for the call.
        let path = unsafe { CStr::from_ptr(path) };
        if let Some(base) = path_base(dirfd, path) {
            write_read(config, kind, &base, path.to_bytes());
        } else {
            config.lost();
        }
    });
}
