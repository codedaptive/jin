use std::ffi::{c_int, c_uint};
use std::process::Command;

use crate::seal_fds_with;

pub fn seal_fds(command: &mut Command, inherits_env: bool) -> &mut Command {
    seal_fds_with(command, close_range, inherits_env)
}

#[cfg(target_os = "linux")]
fn close_range(first: c_uint, last: c_uint) -> c_int {
    // SAFETY: close_range takes only scalar arguments and marks the given range close-on-exec.
    let result = unsafe { libc::syscall(
        libc::SYS_close_range,
        first as libc::c_long,
        last as libc::c_long,
        libc::CLOSE_RANGE_CLOEXEC as libc::c_long,
    ) };
    c_int::try_from(result).unwrap_or(-1)
}

#[cfg(not(target_os = "linux"))]
fn close_range(_: c_uint, _: c_uint) -> c_int {
    -1
}
