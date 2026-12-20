use std::ffi::{c_char, c_int, c_void};

use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::config::current_config;
use crate::quietly::quietly;
use crate::record_exec::record_exec;
use crate::traced_envp::traced_envp;
use crate::untraced_envp::untraced_envp;
use crate::watch::Watch;
use crate::watch_of::watch_of;
use crate::write_record::write_record;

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
    let mut prepared = None;
    let mut mode = Watch::Traced;
    quietly(|| {
        let Some(config) = current_config() else { return };
        if path.is_null() {
            return;
        }
        // SAFETY: the caller supplies a NUL-terminated program name live through the call.
        let image = unsafe { CStr::from_ptr(path) };
        mode = watch_of(config, Path::new(OsStr::from_bytes(image.to_bytes())));
        prepared = match mode {
            Watch::Outside => Some(untraced_envp(config, envp)),
            _ => traced_envp(config, envp),
        };
    });
    let env = prepared.as_ref().map_or(envp, |(_, pointers)| pointers.as_ptr());
    let mut own = 0;
    let child = if pid.is_null() { &mut own as *mut c_int } else { pid };
    // SAFETY: the caller's arguments, with `child` a valid pid slot and `env` either its own envp or one whose
    // strings `prepared` keeps alive.
    let result = unsafe { posix_spawn(child, path, actions, attrs, argv, env) };
    if result == 0 && prepared.is_some() {
        // SAFETY: `child` is the caller's slot or `own`, which posix_spawn filled on success.
        let started = unsafe { *child };
        quietly(|| {
            if let Some(config) = current_config() {
                record_exec(config, started as u32, path);
                if mode != Watch::Traced {
                    let folder = crate::start_folder::start_folder(actions);
                    crate::record_args::record_args(config, argv, folder.as_deref());
                }
                if mode == Watch::Outside {
                    write_record(config, b'A', &[started.to_string().as_bytes()]);
                    return;
                }
                // SAFETY: a successful spawn used this NUL-terminated path, still alive here.
                let image = unsafe { std::ffi::CStr::from_ptr(path) };
                crate::await_start::await_start(config, started as u32, image);
            }
        });
    }
    result
}
