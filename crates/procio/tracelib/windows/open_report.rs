//! `open_report`: opens this process's report file. No unit tests: the library runs only inside a Windows process;
//! proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{CreateFileW, GetCurrentProcessId, INVALID_HANDLE_VALUE};
use crate::report::REPORT;
use core::ptr::{null, null_mut};
use std::sync::PoisonError;

const FILE_APPEND_DATA: u32 = 0x4;
const FILE_SHARE_READ_WRITE_DELETE: u32 = 0x1 | 0x2 | 0x4;
/// Opened, not replaced: a second process given the same pid in one run adds to the first one's report.
const OPEN_ALWAYS: u32 = 4;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;

/// Opens `<the folder holding the library>\reports\<pid>.jtr` for appending (procio makes `reports` before the run).
/// `library` is the library's full path, without its NUL. When it cannot be opened the process has no report, and
/// procio names it as not seen. The handle is kept until the process ends.
pub fn open_report(library: &[u16]) {
    let end = library.iter().rposition(|&unit| unit == u16::from(b'\\') || unit == u16::from(b'/'));
    let mut path = end.and_then(|end| library.get(..end)).unwrap_or_default().to_vec();
    // SAFETY: GetCurrentProcessId has no preconditions.
    let pid = unsafe { GetCurrentProcessId() };
    path.extend(format!("\\reports\\{pid}.jtr").encode_utf16());
    path.push(0);
    // SAFETY: path is NUL-terminated; no security attributes and no template. The library's own import table is
    // never patched, so this open is not recorded.
    let file = unsafe {
        CreateFileW(path.as_ptr(), FILE_APPEND_DATA, FILE_SHARE_READ_WRITE_DELETE, null(), OPEN_ALWAYS,
            FILE_ATTRIBUTE_NORMAL, null_mut())
    };
    if file != INVALID_HANDLE_VALUE {
        REPORT.lock().unwrap_or_else(PoisonError::into_inner).file = file as usize;
    }
}
