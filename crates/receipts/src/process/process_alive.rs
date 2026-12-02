//! Uses `unsafe` for the system calls that ask whether a pid is alive; the standard library has none.
//! On unix, one call: `libc::kill` with signal 0, which sends nothing and only checks the pid.
//! On Windows, four: `OpenProcess` for a query-only handle, `GetLastError` when it refuses, `GetExitCodeProcess` on
//! the handle, and `CloseHandle`.

/// Whether process `pid` is alive. `kill(pid, 0)` succeeding, or failing with `EPERM` (the process exists but
/// belongs to another user), counts as alive. Pid 0 names the caller's process group and a pid past `i32::MAX`
/// would turn negative (a group, or every process), so neither is one process and both give false.
#[cfg(unix)]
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
    std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Whether process `pid` is alive. Pid 0 is the System Idle Process, not a process that can hold anything, so it
/// gives false. `OpenProcess` refusing with `ERROR_ACCESS_DENIED` (the process exists but is protected or another
/// user's) counts as alive, as `EPERM` does on unix; a pid nobody holds is refused with `ERROR_INVALID_PARAMETER`,
/// which is not alive. With a handle, the process is alive while its exit code reads `STILL_ACTIVE`. A process that
/// exited with code 259, the value of `STILL_ACTIVE`, therefore reads as alive: the documented limit of
/// `GetExitCodeProcess`.
#[cfg(windows)]
pub fn process_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    if pid == 0 {
        return false;
    }
    // SAFETY: OpenProcess takes plain integers and touches no memory of ours; the handle it returns, if any, is
    // closed below.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        // SAFETY: GetLastError only reads this thread's last error, set by the OpenProcess call above.
        return unsafe { GetLastError() } == ERROR_ACCESS_DENIED;
    }
    let mut code = 0u32;
    // SAFETY: `handle` is the open process handle from above, with the query right GetExitCodeProcess needs, and
    // `code` is a live u32 the call writes once.
    let read = unsafe { GetExitCodeProcess(handle, &mut code) };
    // SAFETY: `handle` is open, ours, and not used after this call.
    unsafe { CloseHandle(handle) };
    // A failed read still means the process object exists (OpenProcess found it), so it counts as alive.
    read == 0 || code == STILL_ACTIVE as u32
}
