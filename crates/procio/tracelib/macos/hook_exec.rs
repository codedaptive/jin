//! The hook for `execve`, which every exec of libSystem (execvp, execl, ...) reaches.

use std::ffi::c_char;
use std::process;

use crate::config::current_config;
use crate::quietly::quietly;
use crate::record_exec::record_exec;
use crate::substitute::{substitute, Substitute};
use crate::traced_envp::traced_envp;
use crate::write_record::write_record;

extern "C" {
    pub(crate) fn execve(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> i32;
}

pub(crate) unsafe extern "C" fn hook_execve(
    path: *const c_char, argv: *const *const c_char, envp: *const *const c_char,
) -> i32 {
    let mut traced = None;
    let mut sub = None;
    quietly(|| {
        let Some(config) = current_config() else { return };
        traced = traced_envp(config, envp);
        if traced.is_some() {
            sub = substitute(config, path, argv);
            record_exec(config, process::id(), path, sub.as_ref());
            crate::record_args::record_args(config, path, sub.as_ref(), argv, None);
        }
    });
    let untraced = sub.as_ref().is_some_and(|s| s.untraced);
    if !untraced && sub.as_ref().is_some_and(|s| s.failure.is_some()) {
        // SAFETY: __error points to this thread's errno.
        unsafe { *crate::sys::__error() = crate::sys::EPERM };
        return -1;
    }
    let env = if untraced { envp } else { traced.as_ref().map_or(envp, |(_, pointers)| pointers.as_ptr()) };
    let sub_argv = sub.as_ref().and_then(Substitute::argv_ptrs);
    let path = sub.as_ref().map_or(path, |s| s.path.as_ptr());
    let argv = sub_argv.as_ref().map_or(argv, |a| a.as_ptr());
    // SAFETY: the caller's arguments or Jin's copy of the program and its arguments, which `sub` and `sub_argv`
    // keep alive; `env` either the caller's envp or one whose strings `traced` keeps alive.
    let result = unsafe { execve(path, argv, env) };
    if traced.is_some() {
        quietly(|| {
            if let Some(config) = current_config() {
                // SAFETY: __error points to this thread's errno.
                let error = unsafe { *crate::sys::__error() };
                write_record(config, b'F', &[]);
                crate::record_exec::failed_copy(config, sub.as_ref(), error);
            }
        });
    }
    result
}
