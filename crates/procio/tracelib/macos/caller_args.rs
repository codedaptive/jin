use std::ffi::{c_char, CStr, CString};

pub(crate) fn caller_args(argv: *const *const c_char) -> Vec<CString> {
    let mut out = Vec::new();
    let mut at = argv;
    while !at.is_null() {
        // SAFETY: `argv` is a null-terminated array of NUL-terminated strings, as execve and posix_spawn require.
        let entry = unsafe { *at };
        if entry.is_null() {
            break;
        }
        // SAFETY: as above.
        out.push(unsafe { CStr::from_ptr(entry) }.to_owned());
        // SAFETY: `entry` was not the terminator, so the next element is in the array.
        at = unsafe { at.add(1) };
    }
    out
}
