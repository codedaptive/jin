use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{
    OpenProcess, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
};

use super::creation_time::creation_time;

pub fn end_process(pid: u32, started: u64) {
    // SAFETY: OpenProcess takes only values and returns an owned handle or null.
    let handle = unsafe { OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return;
    }
    if creation_time(handle) == Some(started) {
        // SAFETY: the open handle identifies the same process whose creation time matched.
        unsafe { TerminateProcess(handle, 1) };
    }
    // SAFETY: this is the sole close of the handle opened above.
    unsafe { CloseHandle(handle) };
}
