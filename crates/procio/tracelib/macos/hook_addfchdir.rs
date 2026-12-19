use std::ffi::{c_int, c_void, CString};

use crate::quietly::quietly;
use crate::remember::remember;

extern "C" {
    pub(crate) fn posix_spawn_file_actions_addfchdir_np(actions: *mut c_void, fd: c_int) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_addfchdir(actions: *mut c_void, fd: c_int) -> c_int {
    // SAFETY: the caller's arguments, passed through unchanged.
    let result = unsafe { posix_spawn_file_actions_addfchdir_np(actions, fd) };
    if result == 0 {
        quietly(|| {
            let folder = crate::path_base::descriptor_path(fd).and_then(|path| CString::new(path).ok());
            if folder.is_none() {
                if let Some(config) = crate::config::current_config() {
                    config.lost();
                }
            }
            remember(actions as usize, folder);
        });
    }
    result
}
