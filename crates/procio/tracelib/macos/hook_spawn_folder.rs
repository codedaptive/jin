use std::ffi::{c_char, c_int, c_void, CStr, CString};

use crate::quietly::quietly;
use crate::spawn_folders::SPAWN_FOLDERS;

extern "C" {
    pub(crate) fn posix_spawn_file_actions_addchdir_np(actions: *mut c_void, path: *const c_char) -> c_int;
    pub(crate) fn posix_spawn_file_actions_destroy(actions: *mut c_void) -> c_int;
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

pub(crate) unsafe extern "C" fn hook_destroy(actions: *mut c_void) -> c_int {
    quietly(|| remember(actions as usize, None));
    // SAFETY: the caller's argument, passed through unchanged.
    unsafe { posix_spawn_file_actions_destroy(actions) }
}

fn remember(key: usize, folder: Option<CString>) {
    let Ok(mut folders) = SPAWN_FOLDERS.lock() else { return };
    let earlier = folders.iter().position(|(k, _)| *k == key).map(|at| folders.remove(at).1);
    let Some(folder) = folder else { return };
    let folder = match earlier {
        Some(earlier) if !folder.as_bytes().starts_with(b"/") => {
            let mut joined = earlier.into_bytes();
            joined.push(b'/');
            joined.extend_from_slice(folder.as_bytes());
            CString::new(joined).unwrap_or(folder)
        }
        _ => folder,
    };
    folders.push((key, folder));
}
