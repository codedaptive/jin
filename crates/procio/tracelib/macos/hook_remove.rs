use std::ffi::{c_char, c_int, CStr};

use crate::config::current_config;
use crate::path_base::path_base;
use crate::quietly::quietly;
use crate::sys::{unlink, AT_FDCWD};
use crate::write_record::write_record;

extern "C" {
    pub(crate) fn unlinkat(fd: c_int, path: *const c_char, flags: c_int) -> c_int;
    pub(crate) fn rmdir(path: *const c_char) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_unlink(path: *const c_char) -> c_int {
    let result = unsafe { unlink(path) };
    unsafe { removed(result, AT_FDCWD, path) }
}

pub(crate) unsafe extern "C" fn hook_unlinkat(fd: c_int, path: *const c_char, flags: c_int) -> c_int {
    let result = unsafe { unlinkat(fd, path, flags) };
    unsafe { removed(result, fd, path) }
}

pub(crate) unsafe extern "C" fn hook_rmdir(path: *const c_char) -> c_int {
    let result = unsafe { rmdir(path) };
    unsafe { removed(result, AT_FDCWD, path) }
}

unsafe fn removed(result: c_int, fd: c_int, path: *const c_char) -> c_int {
    if result != 0 {
        return result;
    }
    let path = unsafe { CStr::from_ptr(path) };
    quietly(|| {
        if let Some(config) = current_config() {
            if config.reports.iter().any(|report| report.marker.as_c_str() == path) {
                return;
            }
            write_record(config, b'U', &[&path_base(fd, path), path.to_bytes()]);
        }
    });
    result
}
