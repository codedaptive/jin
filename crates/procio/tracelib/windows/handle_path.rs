//! `handle_path`: the full path of an open file or folder. No unit tests: the library runs only inside a Windows
//! process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{GetFinalPathNameByHandleW, Handle};
use crate::wide_call::wide_call;

/// FILE_NAME_NORMALIZED | VOLUME_NAME_DOS: `\\?\C:\...` or `\\?\UNC\server\share\...`.
const NORMALIZED_DOS_NAME: u32 = 0;

/// None for a handle that is not a file or folder on a volume (a console, a pipe), or not open.
pub fn handle_path(handle: Handle) -> Option<String> {
    // SAFETY: the buffer holds `capacity` units, as the call is told; any handle value is only queried.
    wide_call(|buffer, capacity| unsafe { GetFinalPathNameByHandleW(handle, buffer, capacity, NORMALIZED_DOS_NAME) })
        .map(|path| String::from_utf16_lossy(&path))
}
