use std::ffi::{c_char, c_int, c_void, CStr};

use crate::quietly::quietly;
use crate::remember::remember;

extern "C" {
    pub(crate) fn posix_spawn_file_actions_addchdir_np(actions: *mut c_void, path: *const c_char) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_addchdir(actions: *mut c_void, path: *const c_char) -> c_int {
    // SAFETY: the caller's arguments, passed through unchanged.
    let result = unsafe { posix_spawn_file_actions_addchdir_np(actions, path) };
    if result == 0 && !path.is_null() {
        // SAFETY: a non-null path given to addchdir is a NUL-terminated string, alive for the call.
        let path = unsafe { CStr::from_ptr(path) }.to_owned();
        quietly(|| remember(actions as usize, Some(path)));
    }
    result
}
