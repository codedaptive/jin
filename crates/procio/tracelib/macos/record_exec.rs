use std::ffi::{c_char, CStr};

use crate::config::Config;
use crate::path_base::path_base;
use crate::sys::AT_FDCWD;
use crate::write_record::write_record;

pub(crate) fn record_exec(config: &Config, pid: u32, asked: *const c_char) {
    if asked.is_null() {
        return;
    }
    // SAFETY: a non-null program path given to execve or posix_spawn is a NUL-terminated string, alive for the call.
    let asked = unsafe { CStr::from_ptr(asked) };
    let Some(base) = path_base(AT_FDCWD, asked) else {
        return config.lost();
    };
    write_record(config, b'X', &[pid.to_string().as_bytes(), asked.to_bytes(), &base]);
}
