//! `record_exec`: the launch record for a program a process is about to run.

use std::ffi::{c_char, CStr};

use crate::config::Config;
use crate::path_base::path_base;
use crate::substitute::Substitute;
use crate::sys::AT_FDCWD;
use crate::write_record::write_record;

/// Records the image that runs. Every substitution keeps the original program or script
/// so a nested trace without tools can name it even when the copy starts.
pub(crate) fn record_exec(config: &Config, pid: u32, asked: *const c_char, sub: Option<&Substitute>) {
    if asked.is_null() {
        return;
    }
    // SAFETY: a non-null program path given to execve or posix_spawn is a NUL-terminated string, alive for the call.
    let asked = unsafe { CStr::from_ptr(asked) };
    let program = sub.map_or(asked, |s| s.path.as_c_str());
    // Both relative names use the same working directory.
    let relative = if asked.to_bytes().starts_with(b"/") { program } else { asked };
    let Some(base) = path_base(AT_FDCWD, relative) else { return config.lost() };
    let pid = pid.to_string();
    if sub.is_some() {
        write_record(config, b'Y', &[pid.as_bytes(), program.to_bytes(), &base, asked.to_bytes()]);
    } else {
        write_record(config, b'X', &[pid.as_bytes(), program.to_bytes(), &base]);
    }
}
