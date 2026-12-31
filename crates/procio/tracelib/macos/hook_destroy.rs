use std::ffi::{c_int, c_void};

use crate::quietly::quietly;
use crate::remember::remember;

extern "C" {
    pub(crate) fn posix_spawn_file_actions_destroy(actions: *mut c_void) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_destroy(actions: *mut c_void) -> c_int {
    quietly(|| remember(actions as usize, None));
    // SAFETY: the caller's argument, passed through unchanged.
    unsafe { posix_spawn_file_actions_destroy(actions) }
}
