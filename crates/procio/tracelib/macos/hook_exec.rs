use std::ffi::c_char;
use std::process;

use crate::config::current_config;
use crate::quietly::quietly;
use crate::record_exec::record_exec;
use crate::traced_envp::traced_envp;
use crate::write_record::write_record;

extern "C" {
    pub(crate) fn execve(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> i32;
}

pub(crate) unsafe extern "C" fn hook_execve(
    path: *const c_char, argv: *const *const c_char, envp: *const *const c_char,
) -> i32 {
    let mut traced = None;
    quietly(|| {
        let Some(config) = current_config() else { return };
        traced = traced_envp(config, envp);
        if traced.is_some() {
            record_exec(config, process::id(), path);
            crate::record_args::record_args(config, path, argv, None);
        }
    });
    let env = traced.as_ref().map_or(envp, |(_, pointers)| pointers.as_ptr());
    // SAFETY: the caller's arguments with `env` either the caller's envp or one whose strings `traced` keeps alive.
    let result = unsafe { execve(path, argv, env) };
    if traced.is_some() {
        quietly(|| {
            if let Some(config) = current_config() {
                write_record(config, b'F', &[]);
            }
        });
    }
    result
}
