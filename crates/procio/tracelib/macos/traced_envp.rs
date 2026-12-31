//! `traced_envp`: the environment a started process gets, with the library passed on to it.

use std::ffi::{c_char, CStr, CString, OsStr};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use std::ptr;

use crate::config::Config;
use crate::trace_env::{trace_env, LIBRARY, REPORTS};

/// Keeps every enclosing trace even when the child clears its environment. The returned strings
/// own the memory behind the added pointers until spawn or exec returns.
pub(crate) fn traced_envp(config: &Config, envp: *const *const c_char) -> Option<(Vec<CString>, Vec<*const c_char>)> {
    let mut kept = Vec::new();
    let mut existing = None;
    let mut offered = None;
    let mut has_tools = false;
    let mut has_unseen = false;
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
        } else if let Some(value) = bytes.strip_prefix(b"JIN_TRACE_DIR=") {
            offered = Some(Path::new(OsStr::from_bytes(value)));
        } else {
            has_unseen |= bytes.starts_with(b"JIN_UNSEEN=");
            has_tools |= bytes.starts_with(b"JIN_TOOLS=");
            kept.push(entry);
        }
        // SAFETY: `entry` was not the null terminator, so the next element is still in the array.
        at = unsafe { at.add(1) };
    }
    let mut folders: Vec<_> = config.reports.iter().map(|report| report.folder.as_path()).collect();
    // Only a new run supplies a single new folder and the matching dylib. An inherited list
    // or a stray environment variable cannot add a destination or replace the active ones.
    if let (Some(folder), Some(insert)) = (offered, existing) {
        let mut libraries = insert.as_bytes().splitn(2, |byte| *byte == b':');
        if !folders.contains(&folder)
            && folder.ends_with(REPORTS)
            && libraries.next() == Some(folder.with_file_name(LIBRARY).as_os_str().as_bytes())
        {
            folders.push(folder);
            existing = libraries.next().map(OsStr::from_bytes);
        }
    }
    let Ok(reports) = std::env::join_paths(folders) else {
        config.lost();
        return None;
    };
    let mut pairs = trace_env(&config.library, Path::new(&reports), existing);
    // A caller's own setting wins, including an explicit empty value.
    if let Some(tools) = config.tools.as_ref().filter(|_| !has_tools) {
        pairs.push(("JIN_TOOLS".into(), tools.as_os_str().to_owned()));
    }
    if let Some(names) = config.unseen.as_ref().filter(|_| !has_unseen) {
        pairs.push(("JIN_UNSEEN".into(), names.clone()));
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
