use crate::config::current_config;
use crate::path_base::path_base;
use crate::quietly::quietly;
use crate::record_read::record_access;
use crate::sys::AT_FDCWD;
use std::ffi::{c_char, c_int, CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::Ordering;

extern "C" {
    pub(crate) fn mkdir(path: *const c_char, mode: u16) -> c_int;
    pub(crate) fn mkdirat(fd: c_int, path: *const c_char, mode: u16) -> c_int;
    pub(crate) fn mkdtemp(path: *mut c_char) -> *mut c_char;
    pub(crate) fn mkstemp(path: *mut c_char) -> c_int;
}

pub(crate) unsafe extern "C" fn hook_mkdir(path: *const c_char, mode: u16) -> c_int {
    // SAFETY: pass the caller's arguments unchanged to Darwin.
    let result = unsafe { mkdir(path, mode) };
    if result == 0 {
        folder_created(AT_FDCWD, path);
    }
    result
}

pub(crate) unsafe extern "C" fn hook_mkdirat(fd: c_int, path: *const c_char, mode: u16) -> c_int {
    // SAFETY: pass the caller's arguments unchanged to Darwin.
    let result = unsafe { mkdirat(fd, path, mode) };
    if result == 0 {
        folder_created(fd, path);
    }
    result
}

pub(crate) unsafe extern "C" fn hook_mkdtemp(path: *mut c_char) -> *mut c_char {
    // SAFETY: the caller supplies the writable template.
    let result = unsafe { mkdtemp(path) };
    if !result.is_null() {
        folder_created(AT_FDCWD, result);
    }
    result
}

pub(crate) unsafe extern "C" fn hook_mkstemp(path: *mut c_char) -> c_int {
    // SAFETY: the caller supplies the writable template.
    let result = unsafe { mkstemp(path) };
    if result >= 0 {
        record_access(b'C', AT_FDCWD, path);
    }
    result
}

fn folder_created(fd: c_int, path: *const c_char) {
    record_access(b'C', fd, path);
    quietly(|| {
        let Some(config) = current_config() else { return };
        if config.arguments_only {
            return;
        }
        // SAFETY: a successful directory creation supplied a live NUL-terminated name.
        let name = unsafe { CStr::from_ptr(path) };
        let Some(base) = path_base(fd, name) else { return };
        let folder = Path::new(OsStr::from_bytes(&base)).join(OsStr::from_bytes(name.to_bytes()));
        let Ok(real) = folder.canonicalize() else { return };
        let index = config.next_folder.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |i| {
            (i < config.created.len()).then_some(i + 1)
        });
        if let Ok(i) = index {
            let _ = config.created[i].set(real);
        } else {
            config.folders_overflowed.store(true, Ordering::Release);
        }
    });
}
