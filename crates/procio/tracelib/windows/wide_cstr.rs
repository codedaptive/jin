//! `wide_cstr`: a caller's NUL-terminated UTF-16 string as text. No unit tests: the library runs only inside a
//! Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use core::slice;

/// None for a null pointer; unpaired surrogates become U+FFFD.
///
/// # Safety
/// `text` is null or points to a NUL-terminated UTF-16 string.
pub unsafe fn wide_cstr(text: *const u16) -> Option<String> {
    if text.is_null() {
        return None;
    }
    let mut length = 0;
    // SAFETY: the string is NUL-terminated, so every unit up to the NUL is readable.
    while unsafe { *text.add(length) } != 0 {
        length += 1;
    }
    // SAFETY: the `length` units before the NUL, read above.
    Some(String::from_utf16_lossy(unsafe { slice::from_raw_parts(text, length) }))
}
