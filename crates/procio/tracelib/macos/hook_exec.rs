//! The hook for `execve`, which every exec of libSystem (execvp, execl, ...) reaches.

use std::ffi::c_char;
use std::process;

use crate::config::CONFIG;
use crate::quietly::quietly;
use crate::record_exec::record_exec;
use crate::traced_envp::traced_envp;
use crate::write_record::write_record;

extern "C" {
    pub(crate) fn execve(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> i32;
}

/// Records `X` for this process and runs the program with the library passed on in its environment. `execve`
/// returns only on failure: then `F` says the `X` just written did not happen.
pub(crate) unsafe extern "C" fn hook_execve(
    path: *const c_char, argv: *const *const c_char, envp: *const *const c_char,
) -> i32 {
    let mut traced = None;
    quietly(|| {
        let Some(config) = CONFIG.get() else { return };
        traced = traced_envp(config, envp);
        if traced.is_some() {
            record_exec(config, process::id(), path);
        }
    });
    let env = traced.as_ref().map_or(envp, |(_, pointers)| pointers.as_ptr());
    // SAFETY: the caller's arguments, with `env` either its own envp or one whose strings `traced` keeps alive.
    let result = unsafe { execve(path, argv, env) };
    if traced.is_some() {
        quietly(|| {
            if let Some(config) = CONFIG.get() {
                write_record(config, b'F', &[]);
            }
        });
    }
    result
}
