use std::ffi::{c_char, c_int, c_uint, CStr};

use crate::config::current_config;
use crate::path_base::path_base;
use crate::quietly::quietly;
use crate::sys::AT_FDCWD;
use crate::write_record::write_record;

extern "C" {
    pub(crate) fn rename(from: *const c_char, to: *const c_char) -> c_int;
    pub(crate) fn renameat(from_fd: c_int, from: *const c_char, to_fd: c_int, to: *const c_char) -> c_int;
    pub(crate) fn renameatx_np(
        from_fd: c_int, from: *const c_char, to_fd: c_int, to: *const c_char, flags: c_uint,
    ) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_rename(from: *const c_char, to: *const c_char) -> c_int {
    let result = unsafe { rename(from, to) };
    unsafe { renamed(result, AT_FDCWD, from, AT_FDCWD, to, 0) }
}

pub(crate) unsafe extern "C" fn hook_renameat(
    from_fd: c_int, from: *const c_char, to_fd: c_int, to: *const c_char,
) -> c_int {
    let result = unsafe { renameat(from_fd, from, to_fd, to) };
    unsafe { renamed(result, from_fd, from, to_fd, to, 0) }
}

pub(crate) unsafe extern "C" fn hook_renameatx_np(
    from_fd: c_int, from: *const c_char, to_fd: c_int, to: *const c_char, flags: c_uint,
) -> c_int {
    let result = unsafe { renameatx_np(from_fd, from, to_fd, to, flags) };
    unsafe { renamed(result, from_fd, from, to_fd, to, flags) }
}

unsafe fn renamed(
    result: c_int, from_fd: c_int, from: *const c_char, to_fd: c_int, to: *const c_char, flags: c_uint,
) -> c_int {
    const RENAME_SWAP: c_uint = 0x2;
    if result == 0 {
        quietly(|| {
            let Some(config) = current_config() else { return };
            let (from, to) = unsafe { (CStr::from_ptr(from), CStr::from_ptr(to)) };
            let from_base = path_base(from_fd, from);
            let to_base = path_base(to_fd, to);
            write_record(config, b'M', &[&from_base, from.to_bytes(), &to_base, to.to_bytes()]);
            if flags & RENAME_SWAP != 0 {
                write_record(config, b'M', &[&to_base, to.to_bytes(), &from_base, from.to_bytes()]);
            }
        });
    }
    result
}
