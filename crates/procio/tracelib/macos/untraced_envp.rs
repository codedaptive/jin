use std::ffi::{c_char, CStr, CString};
use std::os::unix::ffi::OsStrExt;
use std::ptr;

use crate::config::Config;
use crate::trace_env::LIBRARY;

pub(crate) fn untraced_envp(config: &Config, envp: *const *const c_char) -> (Vec<CString>, Vec<*const c_char>) {
    let mut owned = Vec::new();
    let mut kept = Vec::new();
    let mut at = envp;
    while !at.is_null() {
        // SAFETY: the caller supplies a null-terminated array; iteration stops at the terminator.
        let entry = unsafe { *at };
        if entry.is_null() {
            break;
        }
        // SAFETY: each non-null entry is a NUL-terminated string live through the call.
        let bytes = unsafe { CStr::from_ptr(entry) }.to_bytes();
        if let Some(value) = bytes.strip_prefix(b"DYLD_INSERT_LIBRARIES=") {
            if let Some(insert) = without_tracer(config, value) {
                kept.push(insert.as_ptr());
                owned.push(insert);
            }
        } else if !bytes.starts_with(b"JIN_TRACE_DIR=") {
            kept.push(entry);
        }
        // SAFETY: this entry was not the terminator, so the next slot exists.
        at = unsafe { at.add(1) };
    }
    kept.push(ptr::null());
    (owned, kept)
}

fn without_tracer(config: &Config, value: &[u8]) -> Option<CString> {
    let libraries: Vec<_> = value.split(|byte| *byte == b':').filter(|lib| {
        *lib != config.library.as_os_str().as_bytes()
            && !config.reports.iter().any(|r| *lib == r.folder.with_file_name(LIBRARY).as_os_str().as_bytes())
    }).collect();
    let value = libraries.join(&b':');
    if value.is_empty() {
        return None;
    }
    let mut insert = b"DYLD_INSERT_LIBRARIES=".to_vec();
    insert.extend(value);
    CString::new(insert).ok()
}
