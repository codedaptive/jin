use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_INVALID_PARAMETER, STILL_ACTIVE};
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

pub(crate) fn gone(pid: u32) -> bool {
    // SAFETY: OpenProcess takes only values and returns an owned handle or null.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        // SAFETY: GetLastError only reads this thread's last error.
        return unsafe { GetLastError() } == ERROR_INVALID_PARAMETER;
    }
    let mut code = 0u32;
    // SAFETY: the handle is open and code is a writable u32.
    let read = unsafe { GetExitCodeProcess(handle, &mut code) } != 0;
    // SAFETY: this is the sole close of the handle opened above.
    unsafe { CloseHandle(handle) };
    read && code != STILL_ACTIVE as u32
}
