use std::ffi::{c_char, CStr};
use std::ptr;

pub(crate) unsafe fn without_marker(mut envp: *const *const c_char) -> Vec<*const c_char> {
    let mut kept = Vec::new();
    while !envp.is_null() {
        // SAFETY: the caller supplies a null-terminated array of live C strings.
        let entry = unsafe { *envp };
        if entry.is_null() {
            break;
        }
        // SAFETY: this non-null entry is one of those strings.
        if !unsafe { CStr::from_ptr(entry) }.to_bytes().starts_with(b"JIN_ARGUMENTS_ONLY=") {
            kept.push(entry);
        }
        // SAFETY: the array has at least its terminator after this entry.
        envp = unsafe { envp.add(1) };
    }
    kept.push(ptr::null());
    kept
}
