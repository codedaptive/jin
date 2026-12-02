//! `wide_call`: calls a Win32 function that fills a UTF-16 buffer, growing the buffer until the answer fits. No unit
//! tests: the library runs only inside a Windows process; proved by the Windows ZIT
//! crates/procio/tests/trace_windows.rs.

/// Starts at MAX_PATH and grows up to twice the longest Windows path. `call` gets the buffer and its capacity in
/// units and returns 0 on failure, the length written (less than the capacity) when it fit, or else the capacity
/// or more (GetModuleFileNameW returns the capacity when it cut the name short; GetCurrentDirectoryW and
/// GetFinalPathNameByHandleW return the size they need).
pub fn wide_call(mut call: impl FnMut(*mut u16, u32) -> u32) -> Option<Vec<u16>> {
    let mut capacity: u32 = 260;
    while capacity <= 65_536 {
        let mut buffer = vec![0u16; capacity as usize];
        let written = call(buffer.as_mut_ptr(), capacity);
        if written == 0 {
            return None;
        }
        if written < capacity {
            buffer.truncate(written as usize);
            return Some(buffer);
        }
        capacity = written.max(capacity * 2);
    }
    None
}
