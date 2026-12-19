use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

use super::creation_time::creation_time;

pub fn process_started(pid: u32) -> Option<u64> {
    // SAFETY: OpenProcess takes only values and returns an owned handle or null.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    let started = creation_time(handle);
    // SAFETY: this is the sole close of the handle opened above.
    unsafe { CloseHandle(handle) };
    started
}
