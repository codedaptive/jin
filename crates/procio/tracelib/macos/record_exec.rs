//! `record_exec`: the `X` record for a program a process is about to run.

use std::ffi::{c_char, CStr};

use crate::config::Config;
use crate::path_base::path_base;
use crate::sys::AT_FDCWD;
use crate::write_record::write_record;

/// Records that process `pid` runs `program`, as passed, with the folder a relative `program` is resolved against.
/// Called from inside `quietly`.
pub(crate) fn record_exec(config: &Config, pid: u32, program: *const c_char) {
    if program.is_null() {
        return;
    }
    // SAFETY: a non-null program path given to execve or posix_spawn is a NUL-terminated string, alive for the call.
    let program = unsafe { CStr::from_ptr(program) };
    if let Some(base) = path_base(AT_FDCWD, program) {
        write_record(config, b'X', &[pid.to_string().as_bytes(), program.to_bytes(), &base]);
    }
}
