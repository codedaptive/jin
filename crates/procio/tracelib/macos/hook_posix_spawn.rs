use std::ffi::{c_char, c_int, c_void};

use crate::config::current_config;
use crate::quietly::quietly;
use crate::record_exec::record_exec;
use crate::traced_envp::traced_envp;

extern "C" {
    pub(crate) fn posix_spawn(
        pid: *mut c_int, path: *const c_char, actions: *const c_void, attrs: *const c_void,
        argv: *const *const c_char, envp: *const *const c_char,
    ) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_posix_spawn(
    pid: *mut c_int, path: *const c_char, actions: *const c_void, attrs: *const c_void,
    argv: *const *const c_char, envp: *const *const c_char,
) -> c_int {
    let mut traced = None;
    quietly(|| {
        let Some(config) = current_config() else { return };
        traced = traced_envp(config, envp);
        if traced.is_some() {
            let folder = crate::start_folder::start_folder(actions);
            crate::record_args::record_args(config, path, argv, folder.as_deref());
        }
    });
    let env = traced.as_ref().map_or(envp, |(_, pointers)| pointers.as_ptr());
    let mut own = 0;
    let child = if pid.is_null() { &mut own as *mut c_int } else { pid };
    // SAFETY: the caller's arguments, with `child` a valid pid slot and `env` either its own envp or one whose
    // strings `traced` keeps alive.
    let result = unsafe { posix_spawn(child, path, actions, attrs, argv, env) };
    if result == 0 && traced.is_some() {
        // SAFETY: `child` is the caller's slot or `own`, which posix_spawn filled on success.
        let started = unsafe { *child };
        quietly(|| {
            if let Some(config) = current_config() {
                record_exec(config, started as u32, path);
                // SAFETY: a successful spawn used this NUL-terminated path, still alive here.
                let image = unsafe { std::ffi::CStr::from_ptr(path) };
                crate::await_start::await_start(config, started as u32, image);
            }
        });
    }
    result
}
