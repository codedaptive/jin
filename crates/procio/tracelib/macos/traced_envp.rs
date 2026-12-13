//! `traced_envp`: the environment a started process gets, with the library passed on to it.

use std::ffi::{c_char, CStr, CString, OsStr};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::ptr;

use crate::config::Config;
use crate::trace_env::trace_env;

/// `envp` (null meaning an empty one) without its `DYLD_INSERT_LIBRARIES=` and `JIN_TRACE_DIR=` entries, then the
/// pairs `trace_env` gives for this library, the reports folder and the dropped insert list, so a child started with
/// a cleared environment is still traced and the caller's own libraries load after ours. Returns the added strings,
/// which must outlive the call, and the null-terminated array to pass. None when a pair cannot be a C string.
pub(crate) fn traced_envp(config: &Config, envp: *const *const c_char) -> Option<(Vec<CString>, Vec<*const c_char>)> {
    let mut kept = Vec::new();
    let mut existing = None;
    let mut at = envp;
    while !at.is_null() {
        // SAFETY: `envp` is a null-terminated array of NUL-terminated strings, as execve and posix_spawn require;
        // `at` stops at its null entry.
        let entry = unsafe { *at };
        if entry.is_null() {
            break;
        }
        // SAFETY: as above, `entry` is one of its NUL-terminated strings.
        let bytes = unsafe { CStr::from_ptr(entry) }.to_bytes();
        if let Some(value) = bytes.strip_prefix(b"DYLD_INSERT_LIBRARIES=") {
            existing = Some(OsStr::from_bytes(value));
        } else if !bytes.starts_with(b"JIN_TRACE_DIR=") && !bytes.starts_with(b"JIN_TOOLS=") {
            kept.push(entry);
        }
        // SAFETY: `entry` was not the null terminator, so the next element is still in the array.
        at = unsafe { at.add(1) };
    }
    let mut pairs = trace_env(&config.library, &config.reports, existing);
    if let Some(tools) = &config.tools {
        pairs.push(("JIN_TOOLS".into(), tools.as_os_str().to_owned()));
    }
    let added = pairs
        .into_iter()
        .map(|(name, value)| {
            let mut entry = name.into_vec();
            entry.push(b'=');
            entry.extend_from_slice(value.as_bytes());
            CString::new(entry)
        })
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    kept.extend(added.iter().map(|entry| entry.as_ptr()));
    kept.push(ptr::null());
    Some((added, kept))
}
