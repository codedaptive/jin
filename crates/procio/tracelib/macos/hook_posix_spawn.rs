//! The hook for `posix_spawn`, which libSystem's posix_spawnp reaches.

use std::ffi::{c_char, c_int, c_void};

use crate::config::CONFIG;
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

/// Starts the program with the library passed on in its environment and, once started, records `X` with the
/// child's pid. A caller that passes no pid pointer still gets the child recorded.
pub(crate) unsafe extern "C" fn hook_posix_spawn(
    pid: *mut c_int, path: *const c_char, actions: *const c_void, attrs: *const c_void,
    argv: *const *const c_char, envp: *const *const c_char,
) -> c_int {
    let mut traced = None;
    let mut sub = None;
    quietly(|| {
        let Some(config) = CONFIG.get() else { return };
        traced = traced_envp(config, envp);
        if traced.is_some() {
            sub = substitute(config, path, argv);
            if sub.as_ref().is_some_and(|s| s.failure.is_some()) {
                record_exec(config, std::process::id(), path, sub.as_ref());
            }
        }
    });
    if sub.as_ref().is_some_and(|s| s.failure.is_some()) {
        return crate::sys::EPERM;
    }
    let env = traced.as_ref().map_or(envp, |(_, pointers)| pointers.as_ptr());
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
            if let Some(config) = CONFIG.get() {
                crate::record_exec::failed_copy(config, sub.as_ref(), result);
            }
        });
    } else if result == 0 && traced.is_some() {
        // SAFETY: `child` is the caller's slot or `own`, which posix_spawn filled on success.
        let started = unsafe { *child };
        quietly(|| {
            if let Some(config) = CONFIG.get() {
                record_exec(config, started as u32, path, sub.as_ref());
                // SAFETY: a successful spawn used this NUL-terminated path, still alive here.
                let image = unsafe { std::ffi::CStr::from_ptr(program) };
                crate::await_start::await_start(config, started as u32, image);
            }
        });
    }
    result
}
