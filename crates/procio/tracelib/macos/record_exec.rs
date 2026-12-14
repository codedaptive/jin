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
    let asked = sub.and_then(|s| s.original.as_deref()).unwrap_or(asked);
    let program = sub.map_or(asked, |s| s.path.as_c_str());
    // Both relative names use the same working directory.
    let relative = if asked.to_bytes().starts_with(b"/") { program } else { asked };
    let Some(base) = path_base(AT_FDCWD, relative) else {
        return config.lost();
    };
    let pid = pid.to_string();
    if let Some(error) = sub.and_then(|s| s.failure.as_ref()) {
        write_record(config, b'D', &[pid.as_bytes(), error.as_bytes(), &base, asked.to_bytes()]);
    } else if sub.is_some() {
        write_record(config, b'Y', &[pid.as_bytes(), program.to_bytes(), &base, asked.to_bytes()]);
    } else {
        write_record(config, b'X', &[pid.as_bytes(), program.to_bytes(), &base]);
    }
}

/// A failure to start a prepared copy must not look like an ordinary missing executable.
pub(crate) fn failed_copy(config: &Config, sub: Option<&Substitute>, error: i32) {
    let Some(sub) = sub else { return };
    let Some(original) = sub.original.as_deref() else {
        return;
    };
    if original == sub.path.as_c_str() && sub.failure.is_none() {
        return;
    }
    let Some(base) = path_base(AT_FDCWD, original) else {
        return config.lost();
    };
    let error = sub
        .failure
        .clone()
        .unwrap_or_else(|| format!("cannot start traced copy: {}", std::io::Error::from_raw_os_error(error)));
    write_record(
        config,
        b'D',
        &[&std::process::id().to_string().into_bytes(), error.as_bytes(), &base, original.to_bytes()],
    );
}
