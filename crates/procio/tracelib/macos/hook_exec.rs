use std::ffi::c_char;
use std::process;

use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::config::current_config;
use crate::quietly::quietly;
use crate::record_exec::record_exec;
use crate::traced_envp::traced_envp;
use crate::watch::Watch;
use crate::watch_of::watch_of;
use crate::without_marker::without_marker;
use crate::write_record::write_record;

extern "C" {
    pub(crate) fn execve(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> i32;
}

pub(crate) unsafe extern "C" fn hook_execve(
    path: *const c_char, argv: *const *const c_char, envp: *const *const c_char,
) -> i32 {
    let mut prepared = None;
    let mut fallback = None;
    quietly(|| {
        let Some(config) = current_config() else { return };
        if path.is_null() {
            return;
        }
        // SAFETY: the caller supplies a NUL-terminated program name live through the call.
        let image = unsafe { CStr::from_ptr(path) };
        let mut mode = Watch::Traced;
        prepared = traced_envp(config, envp, |nested| {
            mode = watch_of(config, Path::new(OsStr::from_bytes(image.to_bytes())), true, nested);
            mode == Watch::Arguments
        });
        if prepared.is_none() {
            // SAFETY: execve's caller keeps the terminated environment live through this call.
            fallback = Some(unsafe { without_marker(envp) });
            return;
        }
        record_exec(config, process::id(), path);
        if mode == Watch::Arguments {
            crate::record_args::record_args(config, argv, None);
        }
    });
    let env = prepared.as_ref().map(|(_, pointers)| pointers).or(fallback.as_ref()).map_or(envp, Vec::as_ptr);
    // SAFETY: the caller's arguments with `env` either the caller's envp or one whose strings `prepared` keeps alive.
    let result = unsafe { execve(path, argv, env) };
    if prepared.is_some() {
        quietly(|| {
            if let Some(config) = current_config() {
                write_record(config, b'F', &[]);
            }
        });
    }
    result
}
