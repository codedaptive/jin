//! Uses `unsafe` for one call, `libc::kill` with signal 0: the only way to ask the system whether a pid is alive.
//! Signal 0 sends nothing; the call only checks the pid.

use std::io;

/// Whether process `pid` is alive. `kill(pid, 0)` succeeding, or failing with `EPERM` (the process exists but
/// belongs to another user), counts as alive. Pid 0 names the caller's process group and a pid past `i32::MAX`
/// would turn negative (a group, or every process), so neither is one process and both give false.
pub fn process_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid == 0 {
        return false;
    }
    // SAFETY: kill takes two integers and touches no memory of ours; signal 0 delivers nothing.
    if unsafe { libc::kill(pid, 0) } == 0 {
        return true;
    }
    io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}
