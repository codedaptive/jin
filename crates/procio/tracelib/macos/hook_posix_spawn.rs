//! The hook for `posix_spawn`, which libSystem's posix_spawnp reaches.

use std::ffi::{c_char, c_int, c_void};

use crate::config::current_config;
use crate::quietly::quietly;
use crate::record_exec::record_exec;
use crate::substitute::{substitute, Substitute};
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
    let mut sub = None;
    quietly(|| {
        let Some(config) = current_config() else { return };
        traced = traced_envp(config, envp);
        if traced.is_some() {
            sub = substitute(config, path, argv);
            if sub.as_ref().is_some_and(|s| s.failure.is_some() && !s.untraced) {
                record_exec(config, std::process::id(), path, sub.as_ref());
            }
        }
    });
    let untraced = sub.as_ref().is_some_and(|s| s.untraced);
    if !untraced && sub.as_ref().is_some_and(|s| s.failure.is_some()) {
        return crate::sys::EPERM;
    }
    let env = if untraced { envp } else { traced.as_ref().map_or(envp, |(_, pointers)| pointers.as_ptr()) };
    let sub_argv = sub.as_ref().and_then(Substitute::argv_ptrs);
    let program = sub.as_ref().map_or(path, |s| s.path.as_ptr());
    let argv = sub_argv.as_ref().map_or(argv, |a| a.as_ptr());
    let mut own = 0;
    let child = if pid.is_null() { &mut own as *mut c_int } else { pid };
    // SAFETY: the caller's arguments, with `child` a valid pid slot and `env` either its own envp or one whose
    // strings `traced` keeps alive.
    let result = unsafe { posix_spawn(child, program, actions, attrs, argv, env) };
    if result != 0 && sub.is_some() {
        quietly(|| {
            if let Some(config) = current_config() {
                crate::record_exec::failed_copy(config, sub.as_ref(), result);
            }
        });
    } else if result == 0 && traced.is_some() {
        // SAFETY: `child` is the caller's slot or `own`, which posix_spawn filled on success.
        let started = unsafe { *child };
        quietly(|| {
            if let Some(config) = current_config() {
                record_exec(config, started as u32, path, sub.as_ref());
                let folder = crate::start_folder::start_folder(actions);
                crate::record_args::record_args(config, path, sub.as_ref(), argv, folder.as_deref());
                if untraced {
                    return;
                }
                // SAFETY: a successful spawn used this NUL-terminated path, still alive here.
                let image = unsafe { std::ffi::CStr::from_ptr(program) };
                crate::await_start::await_start(config, started as u32, image);
            }
        });
    }
    result
}
