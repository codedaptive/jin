//! `process_image`: the full path of a running process's program.
//!
//! No sibling unit tests: it opens a real process, which a unit test may not. It is proved on Windows through the
//! traced run by `tests/trace_windows.rs`.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// The longest path Windows names, in UTF-16 units: an extended-length path's limit.
const LONGEST_PATH: usize = 32_768;

/// The Win32 path of the program process `pid` runs (`C:\...`). `None` when the process cannot be opened for a
/// limited query (it has exited, or it is protected or another user's) or its name cannot be read.
pub(crate) fn process_image(pid: u32) -> Option<PathBuf> {
    // SAFETY: plain integers in (no handle inheritance); the handle returned, if any, is closed below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return None;
    }
    let mut name = vec![0u16; LONGEST_PATH];
    let mut len = LONGEST_PATH as u32;
    // SAFETY: `process` is the open handle from above, with the limited-query right the call needs; `name` is a live
    // buffer of `len` UTF-16 units, and the call writes at most that many and sets `len` to the count it wrote.
    let read = unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, name.as_mut_ptr(), &mut len) } != 0;
    // SAFETY: `process` is open, ours, and not used after this call.
    unsafe { CloseHandle(process) };
    read.then(|| PathBuf::from(OsString::from_wide(&name[..len as usize])))
}
