use std::ffi::{c_int, c_void};

use crate::quietly::quietly;
use crate::remember::remember;

extern "C" {
    pub(crate) fn posix_spawn_file_actions_init(actions: *mut c_void) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_init(actions: *mut c_void) -> c_int {
    // SAFETY: the caller's argument, passed through unchanged.
    let result = unsafe { posix_spawn_file_actions_init(actions) };
    quietly(|| remember(actions as usize, None));
    result
}
