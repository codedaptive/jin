//! `object_path`: the path an NT file call names. No unit tests: the library runs only inside a Windows process;
//! proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::ObjectAttributes;
use crate::handle_path::handle_path;
use core::slice;

/// The object name as named (`\??\C:\...` prefixes left on), or, relative to a folder handle, joined to that
/// folder's full path (the folder alone for an empty name). None when the folder's path cannot be had: the name
/// alone would be read against the wrong folder.
///
/// # Safety
/// `attributes` is null or the OBJECT_ATTRIBUTES the caller passed to the call, whose name the call has read.
pub unsafe fn object_path(attributes: *const ObjectAttributes) -> Option<String> {
    // SAFETY: null or the caller's OBJECT_ATTRIBUTES (above).
    let attributes = unsafe { attributes.as_ref() }?;
    // SAFETY: object_name is null or the caller's UNICODE_STRING.
    let name = unsafe { attributes.object_name.as_ref() }.filter(|name| !name.buffer.is_null());
    let named = name.map_or_else(String::new, |name| {
        // SAFETY: a UNICODE_STRING's buffer holds `length` bytes.
        String::from_utf16_lossy(unsafe { slice::from_raw_parts(name.buffer, usize::from(name.length / 2)) })
    });
    if attributes.root_directory.is_null() {
        return Some(named);
    }
    let root = handle_path(attributes.root_directory)?;
    Some(if named.is_empty() { root } else { format!("{root}\\{named}") })
}
